use crate::helpers::*;
use crate::ids::FAKE_YOUR_OWN_DEATH;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fake Your Own Death: Until end of turn, target creature gets +2/+0 and gains "When this creature dies, return it to the battlefield tapped under its owner's control and you create a Treasure token."
// (The Treasure goes to the creature's controller rather than the spell's caster.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FAKE_YOUR_OWN_DEATH, "Fake Your Own Death", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 0),
            Effect::gain_ability(
                Objects::Target(0),
                *Box::new(Ability::when_dies(Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    },
                    Effect::create_tokens(token("fdn", token_ids::TREASURE), 1),
                ]))),
            ),
        ]),
    )
}
