use crate::ids::CONSPICUOUS_SNOOP;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Conspicuous Snoop: Play with the top card of your library revealed.
// You may cast Goblin spells from the top of your library.
// As long as the top card of your library is a Goblin card, this creature has all activated abilities of that card.
pub fn card() -> CardDefinition {
    let top_goblin = || {
        ObjectFilter::card_in_library()
            .you_control()
            .subtype("Goblin")
            .top_of_library()
    };
    CardDefinition::creature(
        CONSPICUOUS_SNOOP,
        "Conspicuous Snoop",
        "{R}{R}",
        &["Goblin", "Rogue"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::PlayWithTopCardRevealed))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: top_goblin(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    // Rule 613.1f: an ability-adding effect.
    .with_ability(Ability::Static(StaticAbility::has_abilities_of(
        top_goblin(),
        false,
    )))
}
