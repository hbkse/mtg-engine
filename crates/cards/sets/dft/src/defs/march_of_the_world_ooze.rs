use crate::helpers::*;
use crate::ids::MARCH_OF_THE_WORLD_OOZE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// March of the World Ooze: Creatures you control have base power and toughness 6/6 and are Oozes in addition to their other types.
// Whenever an opponent casts a spell, if it's not their turn, you create a 3/3 green Elephant creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        MARCH_OF_THE_WORLD_OOZE,
        "March of the World Ooze",
        "{3}{G}{G}{G}",
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: creatures_you_control(),
        changes: CharacteristicChanges {
            set_base_pt: Some((6, 6)),
            add_subtypes: vec!["Ooze".into()],
            ..Default::default()
        },
    }))
    // "If it's not their turn", with two players: an opponent's spell on
    // my turn.
    .with_ability(
        Ability::triggered_if(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            Condition::YourTurn,
            vec![],
            Effect::create_tokens(token("dft", token_ids::ELEPHANT_3_3_GREEN), 1),
        )
        .with_text("Whenever an opponent casts a spell, if it's not their turn, you create a 3/3 green Elephant creature token."),
    )
}
