use crate::ids::BENJAMIN_SISKO_BESIEGED;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Benjamin Sisko, Besieged: Play with the top card of your library revealed.
// You may play lands and cast creature spells from the top of your library.
pub fn card() -> CardDefinition {
    let from_the_top = |card_type, cast_only| {
        Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_library()
                .you_control()
                .with_type(card_type)
                .top_of_library(),
            cast_only,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        })
    };
    CardDefinition::creature(
        BENJAMIN_SISKO_BESIEGED,
        "Benjamin Sisko, Besieged",
        "{4}{G}{G}",
        &["Human", "Officer"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::PlayWithTopCardRevealed))
    .with_ability(from_the_top(CardType::Land, false))
    .with_ability(from_the_top(CardType::Creature, true))
}
