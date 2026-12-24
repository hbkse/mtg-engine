use crate::helpers::token;
use crate::ids::PLUNDERING_BARBARIAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Plundering Barbarian: When this creature enters, choose one —
// • Smash the Chest — Destroy target artifact.
// • Pry It Open — Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLUNDERING_BARBARIAN, "Plundering Barbarian", "{2}{R}", &["Dwarf", "Barbarian"], 2, 2).with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (vec![], Effect::create_tokens(token("afr", token_ids::TREASURE), 1)),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Smash the Chest — Destroy target artifact.\n• Pry It Open — Create a Treasure token."),
    )
}
