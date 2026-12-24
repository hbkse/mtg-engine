use crate::ids::GOD_ETERNAL_KEFNET;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// God-Eternal Kefnet: Flying
// You may reveal the first card you draw each turn as you draw it. Whenever you reveal an instant or sorcery card this way, copy that card and you may cast the copy. That copy costs {2} less to cast.
// When God-Eternal Kefnet dies or is put into exile from the battlefield, you may put it into its owner's library third from the top.
pub fn card() -> CardDefinition {
    let this = ObjectFilter::attached_self();
    CardDefinition::creature(
        GOD_ETERNAL_KEFNET,
        "God-Eternal Kefnet",
        "{2}{U}{U}",
        &["Zombie", "God"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::MayRevealFirstDrawEachTurn))
    .with_ability(
        Ability::triggered(
            Trigger::revealed_this_way(
                ObjectFilter::card_in_hand().any_type(&[CardType::Instant, CardType::Sorcery]),
            ),
            vec![],
            // Rules 707.12 / 601.2f.
            Effect::cast_copy_of(Objects::Triggering, false).costing_less(2),
        )
        .with_text("Whenever you reveal an instant or sorcery card this way, copy that card and you may cast the copy. That copy costs {2} less to cast."),
    )
    .with_ability(
        Ability::triggered(
            // Rules 700.4 / 603.6c / 603.10a.
            Trigger::AnyOf(vec![
                Trigger::dies(this.clone()),
                Trigger::On(EventFilter::leaves_battlefield(this).to(FilterZone::Exile)),
            ]),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::PutIntoLibrary {
                    what: Objects::Triggering,
                    position: LibraryPosition::NthFromTop(3),
                }),
            },
        )
        .with_text("When God-Eternal Kefnet dies or is put into exile from the battlefield, you may put it into its owner's library third from the top."),
    )
}
