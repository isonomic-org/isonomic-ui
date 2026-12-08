// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::categories::Category;
use crate::*;
use isonomic_ui::assets::IconName as AssetIcon;
use isonomic_ui::base::LogicalStyledExt as _;
use isonomic_ui::component::{
    Icon, IconName, TITLE_BAR_HEIGHT,
    button::{Button, ButtonVariants as _},
    command::{CommandEntry, CommandItem},
    h_flex,
    input::{Input, InputEvent, InputState},
    separator::Separator,
    sidebar::{Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenu, SidebarMenuItem},
    status_bar::StatusBar,
    v_flex,
};
use std::collections::{HashMap, HashSet};

fn component_command(name: impl Into<SharedString>) -> CommandEntry {
    CommandItem::new().label(name).into()
}

/// Whether a story stays in the sidebar: its name holds the search text,
/// which is already lower case.
fn story_matches(name: &str, query: &str) -> bool {
    name.to_lowercase().contains(query)
}

/// Where a story sits in the sidebar. The tabs come first, each a row with
/// its icon: the introduction, and the design system that folds open on the
/// pages of the theme's colours, its type and its icons. Below them come the
/// sections, one per catalog category, each under a label with its icon and
/// the number of stories it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Place {
    /// The tab of the introduction.
    Introduction,
    /// The tab of the design system's pages.
    DesignSystem,
    /// The section of a category. `None` is the section of the stories no
    /// category holds.
    Section(Option<Category>),
}

impl Place {
    /// The place of the panel `key` (see [`crate::categories::panel_key`])
    /// whose category is `category`.
    fn of(key: &str, category: Option<Category>) -> Place {
        match key {
            "welcome" => Place::Introduction,
            "theme_colors" | "typography" | "icon" => Place::DesignSystem,
            _ => Place::Section(category),
        }
    }

    /// Where the place stands in the sidebar: the tabs, then the catalog's
    /// categories in its order, then any story the table does not place,
    /// then the duplicate sets.
    fn rank(self) -> usize {
        match self {
            Place::Introduction => 0,
            Place::DesignSystem => 1,
            Place::Section(Some(Category::DuplicateSets)) => Category::ALL.len() + 3,
            Place::Section(Some(category)) => {
                2 + Category::ALL
                    .iter()
                    .position(|c| *c == category)
                    .unwrap_or(Category::ALL.len())
            }
            Place::Section(None) => Category::ALL.len() + 2,
        }
    }

    /// The label of the tab or section.
    fn label(self) -> &'static str {
        match self {
            Place::Introduction => "Introduction",
            Place::DesignSystem => "Design system",
            Place::Section(category) => category.map_or("Other", Category::label),
        }
    }

    /// The icon that leads the label.
    fn icon(self) -> AssetIcon {
        match self {
            Place::Introduction => AssetIcon::Home,
            Place::DesignSystem => AssetIcon::ColorPalette,
            Place::Section(category) => category.map_or(AssetIcon::Information, Category::icon),
        }
    }

    fn is_tab(self) -> bool {
        !matches!(self, Place::Section(_))
    }
}

/// Sorts `items` into the sidebar's places, each item under its own. The
/// places come in [`Place::rank`] order, empty ones left out, and the items
/// keep their order inside each.
fn into_sections<T>(items: impl IntoIterator<Item = (Place, T)>) -> Vec<(Place, Vec<T>)> {
    let mut sections: Vec<(Place, Vec<T>)> = Vec::new();
    for (place, item) in items {
        match sections.iter_mut().find(|(p, _)| *p == place) {
            Some((_, section)) => section.push(item),
            None => sections.push((place, vec![item])),
        }
    }
    sections.sort_by_key(|(place, _)| place.rank());
    sections
}

/// The item rows under a label start where the label's text does, past the
/// label's icon and the gap after it.
const ITEM_INDENT: Pixels = px(24.);

/// The room between the tabs and the first section.
const SECTIONS_GAP: Pixels = px(20.);

/// The label of a tab's row: full ink at the weight of a section's label.
fn tab_label_style(cx: &App) -> StyleRefinement {
    StyleRefinement::default()
        .font_weight(FontWeight::MEDIUM)
        .text_color(cx.theme().foreground)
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
    /// The place of each story in the sidebar, by its panel.
    places: HashMap<EntityId, Place>,
    /// The sidebar's foldable tabs and sections folded away under their
    /// labels.
    folded: HashSet<Place>,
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
                // What the search finds shows, whatever was folded.
                this.folded.clear();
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

        let categories: HashMap<EntityId, Category> = stories
            .iter()
            .flat_map(|(_, stories)| stories)
            .filter_map(|story| {
                let klass = story.read(cx).story_klass.clone()?;
                Some((story.entity_id(), Category::of_story(&klass)?))
            })
            .collect();
        let places = stories
            .iter()
            .flat_map(|(_, stories)| stories)
            .map(|story| {
                let key = story
                    .read(cx)
                    .story_klass
                    .as_deref()
                    .map(crate::categories::panel_key)
                    .unwrap_or_default();
                let category = categories.get(&story.entity_id()).copied();
                (story.entity_id(), Place::of(&key, category))
            })
            .collect();

        let mut this = Self {
            search_input,
            categories,
            places,
            folded: HashSet::new(),
            stories,
            active_group_index: Some(0),
            active_index: Some(0),
            collapsed: false,
            embedded,
            _subscriptions,
        };

        if let Some(init_story) = init_story {
            this.set_active_story(init_story, window, cx);
        } else if let Some(first) = this.stories.first().and_then(|(_, items)| items.first()) {
            // The first story of the gallery, wherever its section stands.
            let name = first.read(cx).name.clone();
            this.select_story(&name, window, cx);
        }

        this
    }

    fn set_active_story(&mut self, name: &str, window: &mut Window, cx: &mut App) {
        let name = name.trim().to_string();
        self.search_input.update(cx, |this, cx| {
            this.set_value(&name, window, cx);
        });
        self.folded.clear();
        let (group_ix, story_ix) = self.locate(&name, cx).unwrap_or((0, 0));
        self.active_group_index = Some(group_ix);
        self.active_index = Some(story_ix);
    }

    /// The section and the place in it of the story called `name`, among
    /// the stories the sidebar lists now.
    fn locate(&self, name: &str, cx: &App) -> Option<(usize, usize)> {
        let names = self
            .visible_stories(cx)
            .into_iter()
            .map(|(_, stories)| {
                stories
                    .iter()
                    .map(|story| story.read(cx).name.clone())
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        find_story_index(
            names
                .iter()
                .map(|group| group.iter().map(|name| name.as_ref())),
            name,
        )
    }

    /// The stories the sidebar lists, in their sections: those the search
    /// text keeps. `active_group_index` counts the sections and
    /// `active_index` the stories in one.
    fn visible_stories(&self, cx: &App) -> Vec<(Place, Vec<Entity<StoryContainer>>)> {
        let query = self.search_input.read(cx).value().trim().to_lowercase();
        into_sections(
            self.stories
                .iter()
                .flat_map(|(_, items)| items)
                .filter(|story| story_matches(&story.read(cx).name, &query))
                .map(|story| {
                    let place = self.places.get(&story.entity_id()).copied();
                    (place.unwrap_or(Place::Section(None)), story.clone())
                }),
        )
    }

    /// Folds the tab or section `place` away, or opens it again.
    fn set_section_open(&mut self, place: Place, open: bool) {
        if open {
            self.folded.remove(&place);
        } else {
            self.folded.insert(place);
        }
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
        if !self
            .page_names(cx)
            .iter()
            .any(|page| page.eq_ignore_ascii_case(name))
        {
            return false;
        }
        self.search_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        let Some((group_ix, story_ix)) = self.locate(name, cx) else {
            return false;
        };
        // The story shows in the sidebar, its section open.
        let section = self.visible_stories(cx)[group_ix].0;
        self.folded.remove(&section);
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
                    // A little air above each section's label.
                    .content_gap(px(8.))
                    .header(
                        v_flex()
                            .w_full()
                            // The window's title bar lies over the top of the
                            // sidebar; the search starts below it, clear of
                            // the window buttons.
                            .pt(TITLE_BAR_HEIGHT)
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
                        |(group_ix, (place, sub_stories))| {
                            let first_section = !place.is_tab()
                                && (group_ix == 0 || stories[group_ix - 1].0.is_tab());
                            let rows = sub_stories.iter().enumerate().map(|(ix, story)| {
                                let item = SidebarMenuItem::new(story.read(cx).name.clone())
                                    .active(
                                        self.active_group_index == Some(group_ix)
                                            && self.active_index == Some(ix),
                                    )
                                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                        this.active_group_index = Some(group_ix);
                                        this.active_index = Some(ix);
                                        cx.notify();
                                    }));
                                if place == Place::Introduction {
                                    // A tab of its own: the row leads with
                                    // the tab's icon and reads in full ink.
                                    item.icon(
                                        Icon::new(place.icon())
                                            .text_color(cx.theme().muted_foreground),
                                    )
                                    .label_style(tab_label_style(cx))
                                } else {
                                    item.label_style(StyleRefinement::default().pl(ITEM_INDENT))
                                }
                            });
                            // Rows close together, a hair apart, so a long
                            // section fits more to the screen.
                            let menu = SidebarMenu::new().gap(px(2.)).pt(px(2.)).children(rows);
                            if place == Place::Introduction {
                                // The introduction is one row with no label
                                // over it.
                                return SidebarGroup::new("").child(menu);
                            }
                            // A label like a tab's row: its icon leading,
                            // the count of a section after it, the chevron
                            // at the far end, the pointing hand, and the
                            // wash under the pointer and deeper held.
                            let mut group = SidebarGroup::new(place.label()).icon(place.icon());
                            if !place.is_tab() {
                                group = group.count(sub_stories.len().to_string());
                            }
                            if first_section {
                                group = group.padding(Edges {
                                    top: SECTIONS_GAP,
                                    ..Default::default()
                                });
                            }
                            group
                                .open(!self.folded.contains(&place))
                                .on_toggle(cx.listener(move |this, open: &bool, _, cx| {
                                    this.set_section_open(place, *open);
                                    cx.notify();
                                }))
                                .child(menu)
                        },
                    )),
            )
            // Room above the panel for the window's title bar, which lies over
            // the top edge.
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .p_2()
                    .pt(TITLE_BAR_HEIGHT)
                    .child(content),
            );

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
    use super::{Place, component_command, find_story_index, into_sections, story_matches};
    use crate::categories::Category;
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
    fn stories_fall_into_sections_in_catalog_order() {
        let section = |category| Place::Section(Some(category));
        let sections = into_sections([
            (section(Category::DuplicateSets), "Duplicates buttons"),
            (section(Category::TextEntry), "Input"),
            (Place::DesignSystem, "Typography"),
            (Place::Section(None), "Unplaced"),
            (section(Category::ButtonsActions), "Button"),
            (Place::Introduction, "Introduction"),
            (section(Category::TextEntry), "Textarea"),
        ]);

        assert_eq!(
            sections,
            vec![
                (Place::Introduction, vec!["Introduction"]),
                (Place::DesignSystem, vec!["Typography"]),
                (section(Category::ButtonsActions), vec!["Button"]),
                (section(Category::TextEntry), vec!["Input", "Textarea"]),
                (Place::Section(None), vec!["Unplaced"]),
                (section(Category::DuplicateSets), vec!["Duplicates buttons"]),
            ]
        );
        assert_eq!(section(Category::TextEntry).label(), "Text entry");
        assert_eq!(Place::Section(None).label(), "Other");
        assert!(Place::Introduction.is_tab() && Place::DesignSystem.is_tab());
        assert!(!section(Category::TextEntry).is_tab());
    }

    #[test]
    fn the_design_pages_sit_under_tabs() {
        let data = Some(Category::DataDisplay);
        assert_eq!(Place::of("welcome", data), Place::Introduction);
        for key in ["theme_colors", "typography", "icon"] {
            assert_eq!(Place::of(key, data), Place::DesignSystem, "{key}");
        }
        assert_eq!(Place::of("table", data), Place::Section(data));
        assert_eq!(Place::of("button", None), Place::Section(None));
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

        // The sidebar lists the stories under their categories, in catalog
        // order, and opens on the first story of the gallery.
        let (sections, active) = gallery.read_with(cx, |gallery, cx| {
            let sections = gallery
                .visible_stories(cx)
                .into_iter()
                .map(|(category, _)| category)
                .collect::<Vec<_>>();
            let active = gallery
                .active_group_index
                .zip(gallery.active_index)
                .map(|(group, ix)| {
                    gallery.visible_stories(cx)[group].1[ix]
                        .read(cx)
                        .name
                        .clone()
                });
            (sections, active)
        });
        let mut expected = vec![Place::Introduction, Place::DesignSystem];
        expected.extend(Category::ALL.map(|c| Place::Section(Some(c))));
        expected.push(Place::Section(Some(Category::DuplicateSets)));
        assert_eq!(sections, expected);
        assert_eq!(active.as_deref(), Some("Introduction"));

        // A section folds under its label and opens again; going to a story
        // by name opens the section it is in.
        gallery.update(cx, |gallery, _| {
            gallery.set_section_open(Place::Section(Some(Category::ButtonsActions)), false)
        });
        assert!(gallery.read_with(cx, |gallery, _| {
            gallery
                .folded
                .contains(&Place::Section(Some(Category::ButtonsActions)))
        }));
        cx.run_until_parked();
        gallery.update_in(cx, |gallery, window, cx| {
            assert!(gallery.select_story("Button", window, cx));
        });
        assert!(gallery.read_with(cx, |gallery, _| gallery.folded.is_empty()));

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

    /// The quads painted in the window, in window pixels, each with its
    /// background and whether it draws a border; a border comes as a quad of
    /// its own over the bounds it rules.
    fn painted(window: &Window) -> Vec<(Bounds<Pixels>, Background, bool)> {
        let scale = window.scale_factor();
        let to_px = |v: ScaledPixels| px(v.as_f32() / scale);
        window
            .painted_quads()
            .into_iter()
            .map(|quad| {
                let b = quad.bounds;
                let w = quad.border_widths;
                let bordered = [w.top, w.right, w.bottom, w.left]
                    .iter()
                    .any(|w| w.as_f32() > 0.);
                (
                    Bounds::new(
                        point(to_px(b.origin.x), to_px(b.origin.y)),
                        size(to_px(b.size.width), to_px(b.size.height)),
                    ),
                    quad.background,
                    bordered,
                )
            })
            .collect()
    }

    /// The whole gallery draws deeper than a test thread's stack allows in
    /// a debug build; see `the_search_narrows_the_sidebar`.
    #[test]
    fn the_panel_is_inset_on_the_sidebar_color() {
        std::thread::Builder::new()
            .stack_size(64 * 1024 * 1024)
            .spawn(|| {
                let mut cx = TestAppContext::single();
                panel_is_inset(&mut cx);
                cx.quit();
            })
            .expect("the test thread starts")
            .join()
            .expect("the test passes");
    }

    fn panel_is_inset(cx: &mut TestAppContext) {
        cx.update(|cx| {
            isonomic_ui::init(cx);
            crate::AppState::init(cx);
            crate::themes::init(cx);
            crate::stories::init(cx);
        });
        let (_gallery, cx) = cx.add_window_view(|window, cx| Gallery::new(None, window, cx));
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let panel = cx
            .debug_bounds("content-panel")
            .expect("the panel is drawn");
        let search = cx
            .debug_bounds("sidebar-search")
            .expect("the search box is drawn");
        let (window_size, sidebar_color, quads) = cx.update(|window, cx| {
            (
                window.viewport_size(),
                Background::from(cx.theme().sidebar),
                painted(window),
            )
        });
        let full = Bounds::new(point(px(0.), px(0.)), window_size);
        let sidebar_width = px(255.);
        let inset = px(8.);
        let on_sidebar_color = |found: &dyn Fn(&Bounds<Pixels>) -> bool| {
            quads
                .iter()
                .find(|(b, bg, _)| *bg == sidebar_color && found(b))
                .map(|(b, _, _)| *b)
        };
        let ruled =
            |bounds: Bounds<Pixels>| quads.iter().any(|(b, _, ruled)| *b == bounds && *ruled);

        // The sidebar's color fills the window behind the panel, and the
        // sidebar and the status bar draw it too, neither with a rule.
        assert!(on_sidebar_color(&|b| *b == full).is_some());
        let sidebar =
            on_sidebar_color(&|b| b.origin == full.origin && b.size.width == sidebar_width)
                .expect("the sidebar is on its color");
        let status_bar = on_sidebar_color(&|b| {
            b.size.width == window_size.width && b.bottom() == full.bottom() && *b != full
        })
        .expect("the status bar is on the sidebar's color");
        assert!(
            !ruled(sidebar),
            "the sidebar draws no rule beside the panel"
        );
        assert!(
            !ruled(status_bar),
            "the status bar draws no rule along its top"
        );
        assert_eq!(sidebar.bottom(), status_bar.top());

        // The panel stands off the sidebar, the window's right edge and the
        // status bar by the same inset, and starts below the title bar.
        assert_eq!(panel.left(), sidebar_width + inset);
        assert_eq!(panel.right(), window_size.width - inset);
        assert_eq!(panel.bottom(), status_bar.top() - inset);
        assert_eq!(panel.top(), TITLE_BAR_HEIGHT);

        // The sidebar's search, too, starts below the title bar.
        assert!(search.top() >= TITLE_BAR_HEIGHT, "{search:?}");
    }
}
