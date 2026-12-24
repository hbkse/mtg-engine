use crate::helpers::*;
use crate::ids::GALADRIEL_GIFT_GIVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Galadriel, Gift-Giver: Whenever Galadriel enters or attacks, choose one —
// • Put a +1/+1 counter on another target creature.
// • Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// • Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(GALADRIEL_GIFT_GIVER, "Galadriel, Gift-Giver", "{3}{G}{G}", &["Elf", "Noble"], 4, 4)
        .legendary()
        .with_ability(
            Ability::triggered_modal(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                None,
                vec![
                    (vec![TargetSpec::creature().other()], plus_counter(0)),
                    (
                        vec![],
                        Effect::create_tokens(token("ltr", token_ids::FOOD), 1),
                    ),
                    (
                        vec![],
                        Effect::create_tokens(token("ltr", token_ids::TREASURE), 1),
                    ),
                ],
                false,
            )
            .with_text("Whenever Galadriel enters or attacks, choose one —\n• Put a +1/+1 counter on another target creature.\n• Create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")\n• Create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
        )
}
