use crate::ids::ASSEMBLE_THE_PLAYERS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Assemble the Players: You may look at the top card of your library any time.
// Once each turn, you may cast a creature spell with power 2 or less from the top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ASSEMBLE_THE_PLAYERS, "Assemble the Players", "{1}{W}")
        .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
        // Rule 601.3: a once-each-turn permission to cast from the top.
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_library()
                .you_control()
                .top_of_library()
                .with_type(CardType::Creature)
                .max_power(2),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: Some(Condition::PermissionUnusedThisTurn),
            additional_costs: vec![],
            life_for_mana_value: false,
        }))
}
