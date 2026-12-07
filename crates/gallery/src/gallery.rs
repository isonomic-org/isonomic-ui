// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::categories::Category;
use crate::*;
use isonomic_ui::base::LogicalStyledExt as _;
use isonomic_ui::component::{
    Icon, IconName,
    button::{Button, ButtonVariants as _},
    command::{CommandEntry, CommandItem},
    h_flex,
    input::{Input, InputEvent, InputState},
    separator::Separator,
    sidebar::{Sidebar, SidebarCollapsible, SidebarHeader, SidebarMenu, SidebarMenuItem},
    status_bar::StatusBar,
    v_flex,
};
use std::collections::HashMap;

fn component_command(name: impl Into<SharedString>) -> CommandEntry {
    CommandItem::new().label(name).into()
}

/// Whether a story stays in the sidebar: its name holds the search text,
/// which is already lower case.
fn story_matches(name: &str, query: &str) -> bool {
    name.to_lowercase().contains(query)
}

fn find_story_index<'a>(
    groups: impl IntoIterator<Item = impl IntoIterator<Item = &'a str>>,
    name: &str,
) -> Option<(usize, usize)> {
    groups
        .into_iter()
        .enumerate()
        .find_map(|(group_ix, group)| {
            group
                .into_iter()
                .position(|story_name| story_name.eq_ignore_ascii_case(name))
                .map(|story_ix| (group_ix, story_ix))
        })
}

pub struct Gallery {
    stories: Vec<(&'static str, Vec<Entity<StoryContainer>>)>,
    active_group_index: Option<usize>,
    active_index: Option<usize>,
    collapsed: bool,
    embedded: bool,
    search_input: Entity<InputState>,
    /// The catalog category of each story, by its panel.
    categories: HashMap<EntityId, Category>,
    _subscriptions: Vec<Subscription>,
}

impl Gallery {
    pub fn new(init_story: Option<&str>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::new_with_mode(init_story, false, window, cx)
    }

    fn new_with_mode(
        init_story: Option<&str>,
        embedded: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search_input = cx.new(|cx| InputState::new(window, cx).placeholder("Search…"));
        let _subscriptions = vec![cx.subscribe(&search_input, |this, _, e, cx| match e {
            InputEvent::Change => {
                this.active_group_index = Some(0);
                this.active_index = Some(0);
                cx.notify()
            }
            _ => {}
        })];
        let mut stories = vec![(
            "",
            vec![
                StoryContainer::panel::<WelcomeStory>(window, cx),
                StoryContainer::panel::<AccordionStory>(window, cx),
                StoryContainer::panel::<AlertStory>(window, cx),
                StoryContainer::panel::<AlertDialogStory>(window, cx),
                StoryContainer::panel::<AppBarStory>(window, cx),
                StoryContainer::panel::<TourStory>(window, cx),
                StoryContainer::panel::<TimelineStory>(window, cx),
                StoryContainer::panel::<MeterStory>(window, cx),
                StoryContainer::panel::<LoadingOverlayStory>(window, cx),
                StoryContainer::panel::<InlineEditStory>(window, cx),
                StoryContainer::panel::<ImageGridStory>(window, cx),
                StoryContainer::panel::<FormattedValueStory>(window, cx),
                StoryContainer::panel::<AspectRatioStory>(window, cx),
                StoryContainer::panel::<AttachmentStory>(window, cx),
                StoryContainer::panel::<AvatarStory>(window, cx),
                StoryContainer::panel::<BadgeStory>(window, cx),
                StoryContainer::panel::<BreadcrumbStory>(window, cx),
                StoryContainer::panel::<BubbleStory>(window, cx),
                StoryContainer::panel::<ButtonStory>(window, cx),
                StoryContainer::panel::<CalendarStory>(window, cx),
                StoryContainer::panel::<CarouselStory>(window, cx),
                StoryContainer::panel::<ChartStory>(window, cx),
                StoryContainer::panel::<CheckboxStory>(window, cx),
                StoryContainer::panel::<CopyButtonStory>(window, cx),
                StoryContainer::panel::<CollapsibleStory>(window, cx),
                StoryContainer::panel::<ColorPickerStory>(window, cx),
                StoryContainer::panel::<ComboboxStory>(window, cx),
                StoryContainer::panel::<CommandStory>(window, cx),
                StoryContainer::panel::<DataTableStory>(window, cx),
                StoryContainer::panel::<DateFieldStory>(window, cx),
                StoryContainer::panel::<DatePickerStory>(window, cx),
                StoryContainer::panel::<DescriptionListStory>(window, cx),
                StoryContainer::panel::<DialogStory>(window, cx),
                StoryContainer::panel::<DiffStory>(window, cx),
                StoryContainer::panel::<DockStory>(window, cx),
                StoryContainer::panel::<DropdownButtonStory>(window, cx),
                StoryContainer::panel::<EditorStory>(window, cx),
                StoryContainer::panel::<EmptyStory>(window, cx),
                StoryContainer::panel::<FormStory>(window, cx),
                StoryContainer::panel::<GridLayoutStory>(window, cx),
                StoryContainer::panel::<GroupBoxStory>(window, cx),
                StoryContainer::panel::<HoverCardStory>(window, cx),
                StoryContainer::panel::<IconStory>(window, cx),
                StoryContainer::panel::<ImageStory>(window, cx),
                StoryContainer::panel::<InputStory>(window, cx),
                StoryContainer::panel::<InputGroupStory>(window, cx),
                StoryContainer::panel::<KeyHintStory>(window, cx),
                StoryContainer::panel::<LabelStory>(window, cx),
                StoryContainer::panel::<LayoutDirectionStory>(window, cx),
                StoryContainer::panel::<ListStory>(window, cx),
                StoryContainer::panel::<MenuStory>(window, cx),
                StoryContainer::panel::<MarkdownStory>(window, cx),
                StoryContainer::panel::<MarkerStory>(window, cx),
                StoryContainer::panel::<MessageStory>(window, cx),
                StoryContainer::panel::<MessageScrollerStory>(window, cx),
                StoryContainer::panel::<NativeMenuStory>(window, cx),
                StoryContainer::panel::<NotificationStory>(window, cx),
                StoryContainer::panel::<NumberInputStory>(window, cx),
                StoryContainer::panel::<OtpInputStory>(window, cx),
                StoryContainer::panel::<PaginationStory>(window, cx),
                StoryContainer::panel::<PopoverStory>(window, cx),
                StoryContainer::panel::<ProgressStory>(window, cx),
                StoryContainer::panel::<QuestionnaireStory>(window, cx),
                StoryContainer::panel::<RadioStory>(window, cx),
                StoryContainer::panel::<RatingStory>(window, cx),
                StoryContainer::panel::<ResizableStory>(window, cx),
                StoryContainer::panel::<RollingNumberStory>(window, cx),
                StoryContainer::panel::<ScrollbarStory>(window, cx),
                StoryContainer::panel::<SelectStory>(window, cx),
                StoryContainer::panel::<SeparatorStory>(window, cx),
                StoryContainer::panel::<SettingsStory>(window, cx),
                StoryContainer::panel::<DrawerStory>(window, cx),
                StoryContainer::panel::<ShimmerStory>(window, cx),
                StoryContainer::panel::<SidebarStory>(window, cx),
                StoryContainer::panel::<SkeletonStory>(window, cx),
                StoryContainer::panel::<SliderStory>(window, cx),
                StoryContainer::panel::<SpeechStory>(window, cx),
                StoryContainer::panel::<SpinnerStory>(window, cx),
                StoryContainer::panel::<StatusBarStory>(window, cx),
                StoryContainer::panel::<StepperStory>(window, cx),
                StoryContainer::panel::<SwitchStory>(window, cx),
                StoryContainer::panel::<TableStory>(window, cx),
                StoryContainer::panel::<TabsStory>(window, cx),
                StoryContainer::panel::<TagStory>(window, cx),
                StoryContainer::panel::<TextareaStory>(window, cx),
                StoryContainer::panel::<ThemeColorsStory>(window, cx),
                StoryContainer::panel::<TimeFieldStory>(window, cx),
                StoryContainer::panel::<TimePickerStory>(window, cx),
                StoryContainer::panel::<TitleBarStory>(window, cx),
                StoryContainer::panel::<ToggleStory>(window, cx),
                StoryContainer::panel::<ToolbarStory>(window, cx),
                StoryContainer::panel::<TooltipStory>(window, cx),
                StoryContainer::panel::<TreeStory>(window, cx),
                StoryContainer::panel::<TypographyStory>(window, cx),
                StoryContainer::panel::<VirtualListStory>(window, cx),
            ],
        )];
        // Then every story of `isonomic-ui-extra`, which `build.rs` lists.
        let extra = crate::stories::extra::panels(window, cx);
        stories[0].1.extend(extra);
        // And last the screens, each a whole window built from those parts.
        let screens = crate::stories::screens::panels(window, cx);
        stories[0].1.extend(screens);
        // After them one page per duplicate set, its members side by side.
        let duplicates = crate::stories::duplicates::panels(window, cx);
        stories[0].1.extend(duplicates);

        let categories = stories
            .iter()
            .flat_map(|(_, stories)| stories)
            .filter_map(|story| {
                let klass = story.read(cx).story_klass.clone()?;
                Some((story.entity_id(), Category::of_story(&klass)?))
            })
            .collect();

        let mut this = Self {
            search_input,
            categories,
            stories,
            active_group_index: Some(0),
            active_index: Some(0),
            collapsed: false,
            embedded,
            _subscriptions,
        };

        if let Some(init_story) = init_story {
            this.set_active_story(init_story, window, cx);
        }

        this
    }

    fn set_active_story(&mut self, name: &str, window: &mut Window, cx: &mut App) {
        let name = name.trim().to_string();
        let exact_index = self
            .stories
            .iter()
            .flat_map(|(_, stories)| stories)
            .filter(|story| {
                story
                    .read(cx)
                    .name
                    .to_lowercase()
                    .contains(&name.to_lowercase())
            })
            .position(|story| story.read(cx).name.eq_ignore_ascii_case(&name));
        self.search_input.update(cx, |this, cx| {
            this.set_value(&name, window, cx);
        });
        self.active_group_index = Some(0);
        self.active_index = Some(exact_index.unwrap_or(0));
    }

    /// The stories the sidebar lists: those the search text keeps.
    /// `active_index` counts along this list.
    fn visible_stories(&self, cx: &App) -> Vec<(&'static str, Vec<Entity<StoryContainer>>)> {
        let query = self.search_input.read(cx).value().trim().to_lowercase();
        self.stories
            .iter()
            .filter_map(|(name, items)| {
                let kept: Vec<_> = items
                    .iter()
                    .filter(|story| story_matches(&story.read(cx).name, &query))
                    .cloned()
                    .collect();
                (!kept.is_empty()).then_some((*name, kept))
            })
            .collect()
    }

    pub(crate) fn command_entries(&self, cx: &App) -> Vec<CommandEntry> {
        self.stories
            .iter()
            .flat_map(|(_, stories)| stories)
            .map(|story| component_command(story.read(cx).name.clone()))
            .collect()
    }

    /// The name of every story, in gallery order: the list the QA runs and
    /// the screenshot tests walk. The duplicate-set pages are left out,
    /// because each only shows stories this list already has.
    pub fn story_names(&self, cx: &App) -> Vec<SharedString> {
        self.stories
            .iter()
            .flat_map(|(_, stories)| stories)
            .filter(|story| !self.is_duplicate_set(story))
            .map(|story| story.read(cx).name.clone())
            .collect()
    }

    /// The name of every page the sidebar lists, in its order: the stories,
    /// then the duplicate-set pages. Any of them can be shown by name.
    pub fn page_names(&self, cx: &App) -> Vec<SharedString> {
        self.stories
            .iter()
            .flat_map(|(_, stories)| stories)
            .map(|story| story.read(cx).name.clone())
            .collect()
    }

    fn is_duplicate_set(&self, story: &Entity<StoryContainer>) -> bool {
        self.categories.get(&story.entity_id()) == Some(&Category::DuplicateSets)
    }

    /// Shows the story called `name`; returns whether the gallery has one.
    pub fn select_story(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let names = self
            .stories
            .iter()
            .map(|(_, stories)| {
                stories
                    .iter()
                    .map(|story| story.read(cx).name.clone())
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let Some((group_ix, story_ix)) = find_story_index(
            names
                .iter()
                .map(|group| group.iter().map(|name| name.as_ref())),
            name,
        ) else {
            return false;
        };

        self.search_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.active_group_index = Some(group_ix);
        self.active_index = Some(story_ix);
        cx.notify();
        true
    }

    pub(crate) fn select_story_index(
        &mut self,
        index: isonomic_ui::component::IndexPath,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if index.section != 0 {
            return false;
        }
        let Some(name) = self
            .stories
            .iter()
            .flat_map(|(_, stories)| stories)
            .nth(index.row)
            .map(|story| story.read(cx).name.clone())
        else {
            return false;
        };
        self.select_story(&name, window, cx)
    }

    pub fn view(init_story: Option<&str>, window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(init_story, window, cx))
    }

    pub fn embedded_view(story: &str, window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new_with_mode(Some(story), true, window, cx))
    }
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let stories = self.visible_stories(cx);

        let active_group = self.active_group_index.and_then(|index| stories.get(index));
        let active_story = self
            .active_index
            .and(active_group)
            .and_then(|group| group.1.get(self.active_index.unwrap()));
        let (story_name, description) =
            if let Some(story) = active_story.as_ref().map(|story| story.read(cx)) {
                (story.name.clone(), story.description.clone())
            } else {
                ("".into(), "".into())
            };

        let current_story = story_name.clone();
        // A duplicate-set page shows components that are already counted.
        let total_components = self
            .stories
            .iter()
            .flat_map(|(_, items)| items)
            .filter(|story| !self.is_duplicate_set(story))
            .count();

        if self.embedded {
            return div()
                .id("embedded-story")
                .size_full()
                .when_some(active_story, |this, story| this.child(story.clone()))
                .into_any_element();
        }

        // The story sits on a panel of its own: inset from the window's
        // edges, its corners rounded, lifted off the chrome by a soft shadow.
        let content = v_flex()
            .id("content-panel")
            .when(cfg!(test), |this| {
                this.debug_selector(|| "content-panel".into())
            })
            .size_full()
            .overflow_hidden()
            .bg(cx.theme().background)
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .shadow(cx.theme().shadow_tokens().md)
            .child(
                h_flex()
                    .flex_row_dir(cx)
                    .id("header")
                    .p_4()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .justify_between()
                    .items_start()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(div().text_2xl().font_semibold().child(story_name))
                            .child(
                                div()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(description),
                            ),
                    ),
            )
            .child(
                div()
                    .id("story")
                    .flex_1()
                    .overflow_y_scroll()
                    .when_some(active_story, |this, active_story| {
                        this.child(active_story.clone())
                    }),
            );

        // The sidebar slides out of the layout when collapsed and back when the
        // toggle in the status bar reopens it.
        let body = h_flex()
            .flex_row_dir(cx)
            .size_full()
            .child(
                Sidebar::new("gallery-sidebar")
                    .w(px(255.))
                    // The panel's inset parts it from the sidebar.
                    .border_r_0()
                    .collapsible(SidebarCollapsible::Offcanvas)
                    .collapsed(self.collapsed)
                    .header(
                        v_flex()
                            .w_full()
                            .gap_4()
                            .child(
                                SidebarHeader::new()
                                    .w_full()
                                    .child(
                                        Icon::new(IconName::Isonomic)
                                            .size_8()
                                            .flex_shrink_0()
                                            .text_color(cx.theme().foreground),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_0()
                                            .text_sm()
                                            .flex_1()
                                            .line_height(relative(1.25))
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .child("Isonomic UI Playground")
                                            .child(
                                                div()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child("Component showcase")
                                                    .text_xs(),
                                            ),
                                    ),
                            )
                            .child(
                                // The kit's search field across the sidebar:
                                // its standard radius, the search icon
                                // leading, a clear button while there is text.
                                div()
                                    .w_full()
                                    .px_1()
                                    .when(cfg!(test), |this| {
                                        this.debug_selector(|| "sidebar-search".into())
                                    })
                                    .child(
                                        Input::new(&self.search_input).search(true).cursor_text(),
                                    ),
                            ),
                    )
                    .children(stories.clone().into_iter().enumerate().map(
                        |(group_ix, (_, sub_stories))| {
                            SidebarMenu::new().children(sub_stories.iter().enumerate().map(
                                |(ix, story)| {
                                    SidebarMenuItem::new(story.read(cx).name.clone())
                                        .active(
                                            self.active_group_index == Some(group_ix)
                                                && self.active_index == Some(ix),
                                        )
                                        .on_click(cx.listener(
                                            move |this, _: &ClickEvent, _, cx| {
                                                this.active_group_index = Some(group_ix);
                                                this.active_index = Some(ix);
                                                cx.notify();
                                            },
                                        ))
                                },
                            ))
                        },
                    )),
            )
            .child(div().flex_1().min_w_0().h_full().p_2().child(content));

        // The sidebar's color runs behind the panel and on into the status
        // bar, which has no rule of its own along its top.
        v_flex()
            .size_full()
            .bg(cx.theme().sidebar)
            .child(div().flex_1().min_h_0().child(body))
            .child(
                StatusBar::new()
                    .border_t_0()
                    .bg(cx.theme().sidebar)
                    .child(
                        Button::new("toggle-sidebar")
                            .ghost()
                            .xsmall()
                            .icon(if self.collapsed {
                                IconName::PanelLeftOpen
                            } else {
                                IconName::PanelLeftClose
                            })
                            .tooltip(if self.collapsed {
                                "Show sidebar"
                            } else {
                                "Hide sidebar"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.collapsed = !this.collapsed;
                                cx.notify();
                            })),
                    )
                    .child(Icon::new(IconName::GalleryVerticalEnd).xsmall())
                    .child(format!("{total_components} components"))
                    .child(Separator::vertical())
                    .when(!current_story.is_empty(), |this| {
                        this.child(current_story.clone())
                    })
                    .right(cx.theme().theme_name().clone())
                    .right(format!("v{}", env!("CARGO_PKG_VERSION")))
                    .right(
                        Button::new("assistant")
                            .ghost()
                            .xsmall()
                            .icon(IconName::Github)
                            .tooltip("Isonomic UI GitHub repository")
                            .on_click(|_, _, cx| cx.open_url(crate::doc_sections::REPOSITORY)),
                    ),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{component_command, find_story_index, story_matches};
    use isonomic_ui::component::command::CommandEntry;

    #[test]
    fn component_command_uses_story_name() {
        let entry = component_command("Command");

        assert!(matches!(entry, CommandEntry::Item(_)));
    }

    #[test]
    fn the_search_text_narrows_by_name_in_any_case() {
        assert!(story_matches("Button", ""));
        assert!(story_matches("Button", "butt"));
        assert!(story_matches("Dropdown Button", "button"));
        assert!(!story_matches("Button", "input"));
    }

    #[test]
    fn story_index_matches_names_without_filtering() {
        let groups = [vec!["Welcome", "Button"], vec!["Command", "Dialog"]];

        assert_eq!(
            find_story_index(groups.iter().map(|group| group.iter().copied()), "command"),
            Some((1, 0))
        );
        assert_eq!(
            find_story_index(groups.iter().map(|group| group.iter().copied()), "missing"),
            None
        );
    }
}

#[cfg(test)]
mod window_tests {
    // The glob also carries GPUI's `test` attribute; keep the built-in one for `#[test]`.
    use super::*;
    use core::prelude::v1::test;

    fn visible(gallery: &Entity<Gallery>, cx: &mut VisualTestContext) -> usize {
        gallery.read_with(cx, |gallery, cx| {
            gallery
                .visible_stories(cx)
                .iter()
                .map(|(_, stories)| stories.len())
                .sum()
        })
    }

    /// The whole gallery draws deeper than a test thread's stack allows in
    /// a debug build, so the test runs on a thread with the room an
    /// application's main thread has.
    #[test]
    fn the_search_narrows_the_sidebar() {
        std::thread::Builder::new()
            .stack_size(64 * 1024 * 1024)
            .spawn(|| {
                let mut cx = TestAppContext::single();
                narrows_the_sidebar(&mut cx);
                cx.quit();
            })
            .expect("the test thread starts")
            .join()
            .expect("the test passes");
    }

    fn narrows_the_sidebar(cx: &mut TestAppContext) {
        // `crate::init` without the translations, which a process can
        // extend only once and another test already does.
        cx.update(|cx| {
            isonomic_ui::init(cx);
            crate::AppState::init(cx);
            crate::themes::init(cx);
            crate::stories::init(cx);
        });
        let (gallery, cx) = cx.add_window_view(|window, cx| Gallery::new(None, window, cx));

        let total = gallery.read_with(cx, |gallery, cx| gallery.page_names(cx).len());
        assert_eq!(visible(&gallery, cx), total);

        // The QA list is the stories alone: a duplicate-set page shows
        // stories that are already on it.
        let (stories, pages) = gallery.read_with(cx, |gallery, cx| {
            (gallery.story_names(cx), gallery.page_names(cx))
        });
        assert_eq!(stories.len() + 66, total);
        assert!(stories.iter().all(|name| !name.starts_with("Duplicates ")));
        assert_eq!(pages[..stories.len()], stories[..], "the pages come last");
        assert!(
            pages[stories.len()..]
                .iter()
                .all(|name| name.starts_with("Duplicates "))
        );

        assert_eq!(
            gallery.read_with(cx, |gallery, _| gallery.categories.len()),
            total,
            "every panel has a category",
        );

        // The search box spans the sidebar: no filter sits beside it.
        cx.run_until_parked();
        let search = cx
            .debug_bounds("sidebar-search")
            .expect("the search box is drawn");
        assert!(
            search.size.width > px(220.),
            "the search box spans the sidebar, {:?} wide",
            search.size.width,
        );

        // The search text narrows the list.
        gallery.update_in(cx, |gallery, window, cx| {
            gallery
                .search_input
                .update(cx, |input, cx| input.set_value("picker", window, cx));
        });
        cx.run_until_parked();
        let found = visible(&gallery, cx);
        assert!(0 < found && found < total);

        // Going to a story by name shows the whole list again.
        gallery.update_in(cx, |gallery, window, cx| {
            assert!(gallery.select_story("Button", window, cx));
        });
        assert_eq!(visible(&gallery, cx), total);
    }
}
