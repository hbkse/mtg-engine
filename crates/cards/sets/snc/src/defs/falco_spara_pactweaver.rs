use crate::helpers::*;
use crate::ids::FALCO_SPARA_PACTWEAVER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Falco Spara, Pactweaver: Flying, trample
// Falco Spara enters with a shield counter on it.
// You may look at the top card of your library any time.
// You may cast spells from the top of your library by removing a counter from a creature you control in addition to paying their other costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALCO_SPARA_PACTWEAVER,
        "Falco Spara, Pactweaver",
        "{1}{G}{W}{U}",
        &["Bird", "Demon"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::shield(),
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .top_of_library(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![Cost::remove_counters_from(creatures_you_control(), None, 1)],
        life_for_mana_value: false,
    }))
}
