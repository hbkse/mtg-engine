use crate::helpers::*;
use crate::ids::RUNEFORGE_CHAMPION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Runeforge Champion: When this creature enters, you may search your library and/or graveyard for a Rune card, reveal it, and put it into your hand. If you search your library this way, shuffle.
// You may pay {1} rather than pay the mana cost for Rune spells you cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUNEFORGE_CHAMPION,
        "Runeforge Champion",
        "{2}{W}",
        &["Dwarf", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_and_or(
                vec![CardSource::Library, CardSource::Graveyard],
                |from| Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from,
                    filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Rune"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            )),
        })
        .with_text("When this creature enters, you may search your library and/or graveyard for a Rune card, reveal it, and put it into your hand. If you search your library this way, shuffle."),
    )
    .with_ability(Ability::Static(StaticAbility::SpellAlternativeCost {
        spells: ObjectFilter::in_zone(FilterZone::Any).subtype("Rune"),
        cost: cost("{1}"),
        once_each_turn: false,
        casters: mtg_engine_core::ability::Who::You,
        x_is: None,
        other: vec![], as_though_flash: false,
}))
}
