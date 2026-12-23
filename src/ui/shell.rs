//! El marco del rediseño: barra de ventana propia, barra lateral y la zona de
//! trabajo de «Dictado» (pantalla `3:484` de Figma).
//!
//! Medidas y colores salen de `design/silb-figma/`
//! dictado-design-context.txt` (capa a capa) y `metadata-arbol-capas.txt`
//! (coordenadas). Aquí no hay ni un color ni un tamaño de letra sueltos: los
//! tonos vienen de [`crate::theme::chrome`] y los tamaños de
//! [`crate::theme::design_type`] (los dos sacados del diseño).
//!
//! Cómo está montada la pantalla (1200×820):
//!
//! ```text
//! Window bar 40 ──────────────────────────────────────────────
//! Sidebar 204 │ Dictation workspace (pt 32 · px 40 · pb 24 · gap 24)
//!             │   Page heading · Recording console · Transcript editor · Footer
//! ```
//!
//! La zona de «Ajustes» sigue siendo el panel de siempre (`settings_view`):
//! la pantalla de Ajustes es otra tarjeta del tablero.

use iced::widget::text::Shaping;
use iced::widget::{
    button, column, container, horizontal_rule, mouse_area, pick_list, row, text, text_editor,
    toggler, Space,
};
use iced::{Alignment, Element, Length, Padding};

use crate::app::{
    feedback_is_warning, language_label, secondary_button, ui_text, Message, SettingsSection,
    Status, WhisprApp, WindowSection, LANGUAGE_OPTIONS,
};
use crate::fonts;
use crate::theme::{self, Chrome, DesignType};
use crate::ui::icons;

/// Margen izquierdo único de la barra lateral: la marca, los elementos de
/// navegación y el pie empiezan en la misma x (el fondo del elemento activo
/// sigue empezando en el borde; el icono cae donde el logo).
const SIDEBAR_CONTENT_PAD: f32 = 12.0;

/// Número de barras del medidor del micrófono (18 en el diseño, de 3 px de
/// ancho y 3 px de separación: 18*3 + 17*3 = 105 px).
const LEVEL_BARS: usize = 18;

/// Alturas (px) de las barras del medidor en el diseño. Son la FORMA del
/// medidor; la altura real de cada barra se escala con el nivel del micrófono
/// (con el micro en silencio se quedan en 3 px, el mínimo).
const LEVEL_SHAPE: [u16; LEVEL_BARS] = [3, 5, 7, 4, 10, 6, 4, 8, 5, 3, 6, 4, 8, 5, 3, 6, 4, 3];

impl WhisprApp {
    /// `Window bar` (40 px): título, botón de tema y botones de ventana propios
    /// (minimizar / maximizar / cerrar, 12 px). La zona del título arrastra la
    /// ventana (la barra del sistema está desactivada).
    pub(crate) fn frame_window_bar(&self, c: Chrome, ty: DesignType) -> Element<'_, Message> {
        let theme_toggle = match self.config.theme_mode() {
            crate::config::ThemeMode::Auto => "◐ Auto",
            crate::config::ThemeMode::Claro => "☀ Claro",
            crate::config::ThemeMode::Oscuro => "☾ Oscuro",
        };
        let drag_zone = mouse_area(
            container(text("Silb").size(ty.chrome).color(c.faint))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_y(Alignment::Center),
        )
        .on_press(Message::DragMainWindow);

        let mut controls = row![].spacing(12.0).align_y(Alignment::Center);
        for (bytes, message) in [
            (icons::MINUS, Some(Message::MinimizeMainWindow)),
            (icons::SQUARE, Some(Message::MaximizeMainWindow)),
            (
                icons::X,
                self.main_window_id.map(Message::WindowCloseRequested),
            ),
        ] {
            let control = button(icons::icon(bytes, 12.0))
                .padding(Padding {
                    top: 4.0,
                    right: 6.0,
                    bottom: 4.0,
                    left: 6.0,
                })
                .style(theme::icon_button);
            let item: Element<'_, Message> = match message {
                Some(message) => control.on_press(message).into(),
                None => control.into(),
            };
            controls = controls.push(item);
        }

        container(
            row![
                drag_zone,
                // El botón de tema vive en una barra de 40 px donde todo el
                // marco es de 11 px: se le da ese tamaño y un relleno apretado en
                // vez del cómodo de los botones de contenido.
                button(ui_text(theme_toggle).size(ty.chrome))
                    .on_press(Message::ToggleTheme)
                    .padding(Padding {
                        top: 4.0,
                        right: 10.0,
                        bottom: 4.0,
                        left: 10.0,
                    })
                    .style(theme::secondary),
                controls,
            ]
            .spacing(16.0)
            .align_y(Alignment::Center)
            .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(theme::WINDOW_BAR_HEIGHT)
        .padding(Padding {
            top: 0.0,
            right: 16.0,
            bottom: 0.0,
            left: 20.0,
        })
        .style(theme::window_bar)
        .into()
    }

    /// `Sidebar` (204 px): marca, navegación, hueco elástico y versión + ayuda.
    pub(crate) fn frame_sidebar(&self, c: Chrome, ty: DesignType) -> Element<'_, Message> {
        // Un solo margen izquierdo para marca, navegación y pie: el contenido
        // empieza en la misma x que el icono de los elementos de navegación.
        let brand = row![
            icons::icon(icons::WHISPR_SYMBOL, 32.0),
            // Marca: solo el texto; el logo (el cuadrado con la onda) se queda.
            text("Silb")
                .size(ty.brand)
                .font(fonts::semibold())
                .color(c.text),
        ]
        .spacing(10.0)
        .align_y(Alignment::Center)
        .padding(Padding {
            top: 0.0,
            right: 0.0,
            bottom: 0.0,
            left: SIDEBAR_CONTENT_PAD,
        });

        // Los dos destinos de la navegación salen de `WindowSection::ALL` (el
        // orden y los nombres viven en el enum, no repetidos aquí).
        let mut nav = column![].spacing(6.0).width(Length::Fill);
        for section in WindowSection::ALL {
            nav = nav.push(nav_item(
                match section {
                    WindowSection::Dictado => icons::AUDIO_LINES,
                    WindowSection::Ajustes => icons::SLIDERS,
                },
                section.label(),
                section == self.window_section(),
                Message::WindowSectionSelected(section),
                c,
                ty,
            ));
        }

        // Ayuda: abre Ajustes en General (la entrada segura). Antes llevaba a
        // Avanzado sin motivo y confundía (sprint final). Lo técnico sigue en
        // Avanzado, pero la ayuda no debe llevar allí de entrada.
        let version = row![
            text(format!("v{}", env!("CARGO_PKG_VERSION")))
                .size(ty.chrome)
                .color(c.faint),
            Space::with_width(Length::Fill),
            button(icons::icon(icons::CIRCLE_HELP, 15.0))
                .padding(2.0)
                .on_press(Message::OpenSettingsSection(SettingsSection::General))
                .style(theme::icon_button),
        ]
        .align_y(Alignment::Center)
        .padding(Padding {
            top: 0.0,
            right: SIDEBAR_CONTENT_PAD,
            bottom: 0.0,
            left: SIDEBAR_CONTENT_PAD,
        });

        container(
            column![brand, nav, Space::with_height(Length::Fill), version,]
                .spacing(32.0)
                .padding(Padding {
                    top: 28.0,
                    right: 16.0,
                    bottom: 20.0,
                    left: 16.0,
                }),
        )
        .width(theme::SIDEBAR_WIDTH)
        .height(Length::Fill)
        .style(theme::sidebar)
        .into()
    }

    /// Zona de trabajo de la pantalla Dictado: cabecera de página, tarjeta de
    /// grabación, tarjeta de transcripción y pie.
    pub(crate) fn dictado_workspace(
        &self,
        c: Chrome,
        ty: DesignType,
        t: &theme::UiPalette,
    ) -> Element<'_, Message> {
        let heading = column![
            text("Dictado")
                .size(ty.title)
                .font(fonts::semibold())
                .color(c.text),
            text("Tu voz, convertida en texto.")
                .size(ty.control)
                .color(c.secondary),
        ]
        .spacing(6.0)
        .width(Length::Fill);

        let mut workspace = column![heading];
        // E15: con el binario de CPU (sin GPU, o /FORCECPU) se dice aquí, a la
        // vista y sin bloquear el dictado; con CUDA/Vulkan no aparece.
        if let Some(aviso) = aviso_backend_cpu(crate::transcribe::backend_name()) {
            workspace = workspace.push(
                ui_text(aviso)
                    .size(ty.chrome)
                    .color(theme::WARN)
                    .shaping(Shaping::Advanced),
            );
        }
        let mut workspace = workspace
            .push(self.recording_card(c, ty, t))
            .push(self.transcript_card(c, ty, t))
            .spacing(24.0)
            .height(Length::Fill);

        // El aviso del turno (corrección pendiente, deshacer, muletillas) solo
        // ocupa sitio cuando hay algo que decir.
        if let Some(feedback) = self.dictado_feedback(c, ty) {
            workspace = workspace.push(feedback);
        }
        workspace = workspace.push(self.dictation_footer(c, ty));

        container(workspace)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 32.0,
                right: 40.0,
                bottom: 24.0,
                left: 40.0,
            })
            .into()
    }

    /// Zona de trabajo de Ajustes (pantalla `3:604`): cabecera de página,
    /// pestañas, contenido con scroll y pie, con el mismo margen
    /// (pt 32 · px 40 · pb 24) que la zona de Dictado.
    pub(crate) fn settings_workspace(
        &self,
        c: Chrome,
        ty: DesignType,
        t: &theme::UiPalette,
    ) -> Element<'_, Message> {
        container(self.settings_view(c, ty, t))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 32.0,
                right: 40.0,
                bottom: 24.0,
                left: 40.0,
            })
            .into()
    }

    /// `Recording console` (190 px): botón redondo de 80 px, estado, atajo en
    /// teclas, medidor de nivel y fila de preferencias (micrófono, idioma,
    /// modelo).
    fn recording_card(
        &self,
        c: Chrome,
        ty: DesignType,
        t: &theme::UiPalette,
    ) -> Element<'_, Message> {
        let mic = self.mic_ui(t);
        let dot_color = mic.color;
        let recording = matches!(self.status, Status::Recording);
        let level = if recording {
            self.mic_level_percent()
        } else {
            0
        };

        // El SVG del micro trae `stroke="white"` dentro; sobre el acento de serie
        // (violeta) el blanco pasa, pero sobre un acento CLARO elegido en Ajustes
        // (#FFD400) se queda en 1,4:1 y el icono desaparece. Se tiñe con la tinta
        // del relleno, la misma que usa el texto de los botones llenos.
        let record_button = button(
            container(icons::icon_colored(
                icons::MIC,
                30.0,
                theme::ink_on(t.accent),
            ))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
        )
        .width(theme::RECORD_BUTTON_SIZE)
        .height(theme::RECORD_BUTTON_SIZE)
        .padding(0.0)
        .on_press(Message::Toggle)
        .style(theme::record);

        let mut status = column![
            row![
                container(Space::new(6.0, 6.0)).style(move |_| theme::dot(dot_color)),
                text(mic.label).size(ty.body).color(c.secondary),
            ]
            .spacing(7.0)
            .align_y(Alignment::Center),
            text(record_headline(&self.status))
                .size(ty.hero)
                .font(fonts::medium())
                .color(c.text),
            text(mic.hint)
                .size(ty.body)
                .color(if matches!(self.status, Status::Error(_)) {
                    // El motivo de un error va en rojo (el resto de pistas,
                    // tenues como en el diseño): un fallo nunca se esconde.
                    t.err
                } else if mic.hint_warn {
                    // Aviso del subsistema de IA (§4): ámbar + texto, nunca solo color.
                    t.warn
                } else {
                    c.faint
                }),
        ]
        .spacing(8.0)
        .width(Length::Fill);

        // Progreso de descarga (tamaño + tiempo que queda, no solo el
        // porcentaje) y aviso del pico del micrófono: se quedan bajo la pista.
        match &self.status {
            Status::Downloading {
                downloaded, total, ..
            } if *total > 0 => {
                let pct = (*downloaded as f32 / *total as f32 * 100.0).min(100.0);
                status = status.push(
                    iced::widget::progress_bar(0.0..=100.0, pct)
                        .width(Length::Fill)
                        .style(move |th| theme::progress(th, c.accent)),
                );
            }
            Status::Recording => {
                let mut pista = row![
                    text(format!("pico {level}%"))
                        .size(ty.chrome)
                        .color(c.faint),
                    Space::with_width(Length::Fill),
                ]
                .align_y(Alignment::Center);
                if let Some(hint) = self.mic_peak_hint() {
                    pista = pista.push(ui_text(hint.label()).size(ty.chrome).color(t.warn));
                }
                status = status.push(pista);
            }
            _ => {}
        }

        let shortcut = column![self.keycaps(c, ty), self.mic_level(level)]
            .spacing(12.0)
            .align_x(Alignment::End);

        let control = row![record_button, status, shortcut]
            .spacing(24.0)
            .align_y(Alignment::Center)
            .padding(24.0)
            .width(Length::Fill);

        container(column![
            container(control).width(Length::Fill),
            horizontal_rule(1).style(theme::divider_rule),
            self.recording_preferences(c, ty),
        ])
        .width(Length::Fill)
        .style(theme::card)
        .into()
    }

    /// Fila de preferencias de grabación (62 px): micrófono, idioma, modelo en
    /// uso y acceso a Ajustes → Dictado.
    fn recording_preferences(&self, c: Chrome, ty: DesignType) -> Element<'_, Message> {
        let mic_pick = pick_list(
            self.input_devices.clone(),
            self.config.input_device.clone(),
            Message::InputDeviceSelected,
        )
        .placeholder("(por defecto)")
        .width(244.0)
        .text_size(ty.control)
        .padding(Padding {
            top: 10.0,
            right: 12.0,
            bottom: 10.0,
            left: 12.0,
        })
        .style(theme::pick_list);

        let lang_pick = pick_list(
            LANGUAGE_OPTIONS
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>(),
            Some(language_label(&self.config.language)),
            Message::LanguageSelected,
        )
        .placeholder("Idioma")
        .width(160.0)
        .text_size(ty.control)
        .padding(Padding {
            top: 10.0,
            right: 12.0,
            bottom: 10.0,
            left: 12.0,
        })
        .style(theme::pick_list);

        let model = row![
            icons::icon(icons::CPU, 15.0),
            text(self.config.selected_model().label())
                .size(ty.body)
                .color(c.secondary),
        ]
        .spacing(7.0)
        .align_y(Alignment::Center);

        container(
            row![
                mic_pick,
                lang_pick,
                container(model).width(Length::Fill),
                button(icons::icon(icons::SLIDERS_SM, 16.0))
                    .padding(2.0)
                    .on_press(Message::OpenSettingsSection(SettingsSection::Dictado))
                    .style(theme::icon_button),
            ]
            .spacing(12.0)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .height(62.0)
        .align_y(Alignment::Center)
        .padding(Padding {
            top: 0.0,
            right: 24.0,
            bottom: 0.0,
            left: 24.0,
        })
        .into()
    }

    /// Atajo global en teclas (una por cada tecla del atajo registrado).
    fn keycaps(&self, c: Chrome, ty: DesignType) -> Element<'_, Message> {
        let mut keys = row![].spacing(4.0).align_y(Alignment::Center);
        for key in keycap_labels(&self.hotkey_label) {
            keys = keys.push(
                container(ui_text(key).size(ty.chrome).color(c.secondary))
                    .padding(Padding {
                        top: theme::KEYCAP_PADDING[0],
                        right: theme::KEYCAP_PADDING[1],
                        bottom: theme::KEYCAP_PADDING[0],
                        left: theme::KEYCAP_PADDING[1],
                    })
                    .style(theme::keycap),
            );
        }
        keys.into()
    }

    /// Medidor de nivel del micrófono (105×17 px del diseño).
    fn mic_level(&self, level: u32) -> Element<'_, Message> {
        let mut bars = row![].spacing(3.0).height(17.0).align_y(Alignment::Center);
        for height in level_bar_heights(level) {
            bars = bars.push(
                container(Space::with_width(3.0))
                    .width(3.0)
                    .height(height as f32)
                    .style(theme::level_bar),
            );
        }
        bars.into()
    }

    /// `Transcript editor`: cabecera con acciones, texto editable y pie con el
    /// contador de palabras.
    fn transcript_card(&self, c: Chrome, ty: DesignType, t: &theme::UiPalette) -> Element<'_, Message> {
        // Cabecera de 64 px: el contenido se centra en VERTICAL (el nodo
        // `3:574` del diseño pone «Transcripción» a y=22 dentro de 64 px). Sin
        // `align_y` el título y los botones se pegaban arriba.
        let toolbar = container(
            row![
                text("Transcripción")
                    .size(ty.nav)
                    .font(fonts::medium())
                    .color(c.text),
                Space::with_width(Length::Fill),
                self.clear_control(c, ty),
                self.inject_control(c, ty),
                self.copy_control(c, ty),
            ]
            .spacing(10.0)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .height(64.0)
        .align_y(Alignment::Center)
        .padding(Padding {
            top: 0.0,
            right: 24.0,
            bottom: 0.0,
            left: 24.0,
        });

        let body = container(
            text_editor(&self.transcript_editor)
                .placeholder(self.placeholder_text.as_str())
                .on_action(Message::TranscriptEdited)
                .size(ty.transcript)
                .line_height(1.7)
                .padding(0.0)
                .height(Length::Fill)
                .style(theme::transcript_editor),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: 26.0,
            right: 28.0,
            bottom: 24.0,
            left: 28.0,
        });

        // Pie de 42 px: el contenido se centra en VERTICAL sobre la línea
        // divisoria (nodo `3:589`: «Texto editable» a y=13.5 dentro de 42).
        // Entre medias va la marca del turno (§2): solo si el último turno lo
        // tocó la IA — sin IA no se pinta nada, nada de ruido.
        let mut footer = row![
            row![
                icons::icon_colored(icons::PENCIL, 13.0, c.faint),
                text("Texto editable").size(ty.chrome).color(c.faint),
            ]
            .spacing(7.0)
            .align_y(Alignment::Center),
        ];
        if let Some(marca) = &self.last_turn_ai {
            footer = footer.push(
                row![
                    icons::icon_colored(icons::SPARKLES, 13.0, t.accent_text),
                    text(format!("Último turno: {marca}"))
                        .size(ty.chrome)
                        .color(t.accent_text),
                ]
                .spacing(6.0)
                .align_y(Alignment::Center)
                .padding(Padding {
                    top: 0.0,
                    right: 0.0,
                    bottom: 0.0,
                    left: 16.0,
                }),
            );
        }
        footer = footer
            .push(Space::with_width(Length::Fill))
            .push(
                text(format!("{} palabras", word_count(&self.transcript)))
                    .size(ty.chrome)
                    .color(c.faint),
            );
        let status = container(footer.align_y(Alignment::Center))
        .width(Length::Fill)
        .height(42.0)
        .align_y(Alignment::Center)
        .padding(Padding {
            top: 0.0,
            right: 24.0,
            bottom: 0.0,
            left: 24.0,
        });

        container(column![
            toolbar,
            horizontal_rule(1).style(theme::divider_rule),
            body,
            horizontal_rule(1).style(theme::divider_rule),
            status,
        ])
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::card)
        .into()
    }

    /// «Limpiar» con la confirmación de siempre (borrar la nota es
    /// destructivo: el primer clic arma, el segundo borra). Con la nota vacía no
    /// hay nada que borrar: el botón sale DESHABILITADO (iced pinta
    /// `Status::Disabled`, que ahora se ve apagado) en vez de activo.
    ///
    /// El icono de la papelera se tiñe con el MISMO tono que el texto del botón
    /// (secundario cuando se puede, tenue cuando no): el SVG traía un color fijo
    /// y con el botón apagado quedaba más claro que su rótulo.
    fn clear_control(&self, c: Chrome, ty: DesignType) -> Element<'_, Message> {
        if self.clear_armed {
            return row![
                text("¿Borrar la nota?")
                    .size(theme::FONT_XS)
                    .color(theme::WARN),
                button(ui_text("Sí, borrar").size(ty.control))
                    .on_press(Message::ClearTranscript)
                    .padding(theme::SECONDARY_BUTTON_PADDING)
                    .style(theme::primary),
                secondary_button("No").on_press(Message::ClearPressed),
            ]
            .spacing(8.0)
            .align_y(Alignment::Center)
            .into();
        }
        let has_text = word_count(&self.transcript) > 0;
        let icon_color = if has_text { c.secondary } else { c.faint };
        let limpiar = button(
            row![
                icons::icon_colored(icons::TRASH, 15.0, icon_color),
                ui_text("Limpiar").size(ty.control),
            ]
            .spacing(8.0)
            .align_y(Alignment::Center),
        )
        .padding(Padding {
            top: theme::ACTION_BUTTON_PADDING[0],
            right: theme::ACTION_BUTTON_PADDING[1],
            bottom: theme::ACTION_BUTTON_PADDING[0],
            left: theme::ACTION_BUTTON_PADDING[1],
        })
        .style(theme::secondary);
        if has_text {
            limpiar.on_press(Message::ClearPressed).into()
        } else {
            limpiar.into()
        }
    }

    /// «Otra vez» / «Escribir en app»: vuelve a escribir el último turno.
    /// Usa el mismo relleno que «Copiar texto» para que la fila quede a la misma
    /// altura (en el sprint final la mezcla de rellenos la dejaba desplazada).
    fn inject_control(&self, _c: Chrome, ty: DesignType) -> Element<'_, Message> {
        let label = if self.config.auto_inject.unwrap_or(true) {
            "Otra vez"
        } else {
            "Escribir en app"
        };
        let btn = button(ui_text(label).size(ty.control))
            .padding(Padding {
                top: theme::ACTION_BUTTON_PADDING[0],
                right: theme::ACTION_BUTTON_PADDING[1],
                bottom: theme::ACTION_BUTTON_PADDING[0],
                left: theme::ACTION_BUTTON_PADDING[1],
            })
            .style(theme::secondary);
        if self.last_turn.is_empty() {
            btn.into()
        } else {
            btn.on_press(Message::InjectLast).into()
        }
    }

    /// «Copiar texto» (la acción principal de la tarjeta). Sin texto no hay nada
    /// que copiar: sale DESHABILITADO (no activo).
    ///
    /// El icono se tiñe con la tinta del botón en cada estado (oscura sobre el
    /// relleno de acento, tenue cuando está deshabilitado): el SVG traía
    /// `stroke="white"` fijo y con el botón apagado quedaba blanco puro, más
    /// brillante que su propio texto.
    fn copy_control(&self, c: Chrome, ty: DesignType) -> Element<'_, Message> {
        let label = if self.copied_at.is_some() {
            "✓ Copiado"
        } else {
            "Copiar texto"
        };
        let has_text = word_count(&self.transcript) > 0;
        let icon_color = if has_text {
            theme::ink_on(c.accent)
        } else {
            c.faint
        };
        let copiar = button(
            row![
                icons::icon_colored(icons::COPY, 16.0, icon_color),
                ui_text(label).size(ty.control).font(fonts::medium()),
            ]
            .spacing(8.0)
            .align_y(Alignment::Center),
        )
        .padding(Padding {
            top: theme::ACTION_BUTTON_PADDING[0],
            right: theme::ACTION_BUTTON_PADDING[1],
            bottom: theme::ACTION_BUTTON_PADDING[0],
            left: theme::ACTION_BUTTON_PADDING[1],
        })
        .style(theme::primary);
        if has_text {
            copiar.on_press(Message::CopyTranscript).into()
        } else {
            copiar.into()
        }
    }

    /// Aviso del último turno (cambio pendiente, corrección aplicada con
    /// deshacer, muletillas quitadas). `None` si no hay nada que decir: el diseño
    /// no reserva sitio para esta línea.
    fn dictado_feedback(&self, c: Chrome, ty: DesignType) -> Option<Element<'_, Message>> {
        if let Some(_diff) = self.pending_diff.as_ref() {
            let label = self
                .last_correction
                .as_deref()
                .unwrap_or("Corrección IA pendiente de confirmación");
            return Some(
                row![
                    text(label)
                        .size(ty.body)
                        .color(c.accent_active)
                        .shaping(Shaping::Advanced),
                    button(ui_text("Aplicar"))
                        .on_press(Message::ApplyPendingDiff)
                        .padding(theme::SECONDARY_BUTTON_PADDING)
                        .style(theme::primary),
                    secondary_button("Descartar").on_press(Message::DiscardPendingDiff),
                ]
                .spacing(8.0)
                .align_y(Alignment::Center)
                .into(),
            );
        }
        if let Some(corr) = &self.last_correction {
            let color = if feedback_is_warning(corr) {
                theme::WARN
            } else {
                theme::OK
            };
            let mut fila = row![text(corr.as_str())
                .size(ty.body)
                .color(color)
                .shaping(Shaping::Advanced)]
            .spacing(8.0)
            .align_y(Alignment::Center);
            if self.undo_state.is_some() {
                fila =
                    fila.push(secondary_button("↩ Deshacer").on_press(Message::UndoLastCorrection));
            }
            if self.cleared_backup.is_some() {
                fila = fila.push(
                    secondary_button("↩ Deshacer borrado").on_press(Message::UndoClearTranscript),
                );
            }
            return Some(fila.into());
        }
        if !self.removed_fillers.is_empty() {
            return Some(
                text(format!(
                    "Muletillas eliminadas: {}",
                    self.removed_fillers.join(", ")
                ))
                .size(ty.body)
                .color(c.faint)
                .into(),
            );
        }
        None
    }

    /// `Dictation footer`: interruptor de corrección IA + promesa de
    /// privacidad (honesta: si el corrector sale a la nube, lo dice).
    fn dictation_footer(&self, c: Chrome, ty: DesignType) -> Element<'_, Message> {
        // (0.7.1) El pie dice el modo real: en Reescritura se llama al modelo en
        // cada turno y eso no es «corrección».
        let modo = self.config.ai_mode();
        let enabled = modo != crate::config::AiMode::Off;
        let nombre = if modo == crate::config::AiMode::Reescritura {
            "Reescritura IA"
        } else {
            "Corrección IA"
        };
        let ai_state = if !enabled {
            "Desactivada".to_string()
        } else {
            match &self.llm_status {
                crate::app::LlmStatus::Ready { .. } => format!(
                    "Activa · {}",
                    crate::app::short_model_name(&self.config.llm_settings().model)
                ),
                crate::app::LlmStatus::Disabled(reason) if !reason.is_empty() => {
                    format!("Inactiva — {reason}")
                }
                _ => "Comprobando…".to_string(),
            }
        };

        // Aviso honesto SOLO si el corrector sale a la nube: con la corrección
        // local (o apagada) el «nada sale de tu PC» sobraba con el README y se
        // quitó.
        let cloud_correction = enabled
            && matches!(
                self.config.correction_provider(),
                crate::config::CorrectionProvider::Cloud
            );
        let mut footer = row![
            row![
                icons::icon(icons::SPARKLES, 15.0),
                text(nombre).size(ty.body).color(c.secondary),
                toggler(enabled)
                    .on_toggle(Message::ToggleAiCorrection)
                    .size(22.0)
                    .style(theme::toggler),
                text(ai_state).size(ty.chrome).color(c.faint),
            ]
            .spacing(10.0)
            .align_y(Alignment::Center),
            Space::with_width(Length::Fill),
        ]
        .width(Length::Fill)
        .align_y(Alignment::Center);
        if cloud_correction {
            footer = footer.push(
                row![
                    icons::icon(icons::HARD_DRIVE, 14.0),
                    text(crate::app::CLOUD_CORRECTION_NOTICE)
                        .size(ty.chrome)
                        .color(c.faint),
                ]
                .spacing(7.0)
                .align_y(Alignment::Center),
            );
        }
        footer.into()
    }
}

/// Un elemento de navegación de la barra lateral (40 px de alto).
///
/// El contenido se centra en VERTICAL dentro de los 40 px (el `button` con
/// altura fija no centra a su hijo: sin el `container` de `Fill`, el icono y el
/// texto se quedaban pegados arriba de la pastilla). El icono va teñido según
/// el estado —acento en la sección activa, secundario en la otra— y el rótulo
/// activo usa Inter Medium, como el diseño.
fn nav_item<'a>(
    bytes: &'static [u8],
    label: &'static str,
    active: bool,
    message: Message,
    c: Chrome,
    ty: DesignType,
) -> Element<'a, Message> {
    let icon_color = if active { c.accent_active } else { c.secondary };
    let content = row![
        icons::icon_colored(bytes, 18.0, icon_color),
        text(label)
            .size(ty.nav)
            .font(if active {
                fonts::medium()
            } else {
                fonts::regular()
            })
            .color(if active { c.text } else { c.secondary }),
    ]
    .spacing(11.0)
    .align_y(Alignment::Center);

    button(
        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_y(Alignment::Center)
            .padding(Padding {
                top: 0.0,
                right: 0.0,
                bottom: 0.0,
                left: SIDEBAR_CONTENT_PAD,
            }),
    )
    .height(40.0)
    .width(Length::Fill)
    .padding(0)
    .on_press(message)
    .style(move |th, status| theme::nav_item(th, status, active))
    .into()
}

/// Acción principal de la tarjeta de grabación (texto grande del diseño:
/// «Iniciar dictado» cuando está listo).
fn record_headline(status: &Status) -> &'static str {
    match status {
        Status::Idle => "Iniciar dictado",
        Status::Recording => "Detener y transcribir",
        Status::Transcribing => "Transcribiendo…",
        Status::Correcting => "Corrigiendo con IA…",
        Status::Downloading { .. } => "Descargando el modelo…",
        Status::Error(_) => "Error",
    }
}

/// Teclas del atajo registrado (`Ctrl+Shift+D` → `["Ctrl", "Shift", "D"]`).
fn keycap_labels(hotkey_label: &str) -> Vec<&str> {
    hotkey_label.split('+').map(str::trim).collect()
}

/// Palabras de la nota (el contador del pie del editor del diseño).
fn word_count(transcript: &str) -> usize {
    transcript.split_whitespace().count()
}

/// Altura de cada barra del medidor para un nivel 0..=100. Con el micro en
/// silencio todas se quedan en el mínimo (3 px): el medidor nunca miente.
fn level_bar_heights(level: u32) -> [u16; LEVEL_BARS] {
    let level = level.min(100) as f32;
    let mut heights = [3u16; LEVEL_BARS];
    for (slot, shape) in heights.iter_mut().zip(LEVEL_SHAPE) {
        *slot = ((shape as f32 * level / 100.0).round() as u16).max(3);
    }
    heights
}

/// Aviso visible cuando el binario es el de CPU (`backend_name()` = "cpu": un
/// equipo sin GPU o `/FORCECPU`). Con CUDA o Vulkan no hay nada que avisar.
pub(crate) fn aviso_backend_cpu(backend: &str) -> Option<&'static str> {
    (backend == "cpu").then_some(
        "Sin GPU: Silb usa CPU y puede no seguir el tiempo real. \
         En Ajustes → Avanzado se ve el backend.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_aviso_de_cpu_solo_sale_con_el_backend_de_cpu() {
        assert!(aviso_backend_cpu("cpu").is_some());
        assert!(aviso_backend_cpu("cuda").is_none());
        assert!(aviso_backend_cpu("vulkan").is_none());
    }

    #[test]
    fn la_accion_principal_cambia_con_el_estado_sin_perder_la_pista() {
        assert_eq!(record_headline(&Status::Idle), "Iniciar dictado");
        assert_eq!(record_headline(&Status::Recording), "Detener y transcribir");
        assert_eq!(record_headline(&Status::Transcribing), "Transcribiendo…");
        assert_eq!(record_headline(&Status::Correcting), "Corrigiendo con IA…");
        assert_eq!(
            record_headline(&Status::Downloading {
                model: crate::transcribe::Model::Base,
                downloaded: 1,
                total: 2
            }),
            "Descargando el modelo…"
        );
        assert_eq!(record_headline(&Status::Error("x".into())), "Error");
    }

    #[test]
    fn las_teclas_del_atajo_salen_del_atajo_registrado() {
        assert_eq!(keycap_labels("Ctrl+Shift+D"), vec!["Ctrl", "Shift", "D"]);
        assert_eq!(keycap_labels("Alt+Space"), vec!["Alt", "Space"]);
        assert_eq!(
            keycap_labels("Ctrl+Alt+Shift+Space"),
            vec!["Ctrl", "Alt", "Shift", "Space"]
        );
    }

    #[test]
    fn el_contador_de_palabras_cuenta_palabras_de_verdad() {
        assert_eq!(word_count(""), 0);
        assert_eq!(word_count("  \n "), 0);
        assert_eq!(word_count("El jueves revisamos la propuesta"), 5);
        assert_eq!(word_count("una\ndos\ttres"), 3);
    }

    #[test]
    fn el_medidor_nunca_miente_en_silencio() {
        let silencio = level_bar_heights(0);
        assert_eq!(silencio, [3u16; LEVEL_BARS]);
        // A tope, cada barra llega a su forma máxima del diseño.
        assert_eq!(level_bar_heights(100), LEVEL_SHAPE);
        // Sube siempre y nunca baja del mínimo.
        let medio = level_bar_heights(50);
        assert!(medio.iter().all(|h| *h >= 3));
        assert!(medio.iter().zip(silencio).all(|(a, b)| *a >= b));
        assert!(medio.iter().zip(LEVEL_SHAPE).all(|(a, b)| *a <= b));
        assert!(level_bar_heights(999).iter().all(|h| *h <= 10));
    }
}
