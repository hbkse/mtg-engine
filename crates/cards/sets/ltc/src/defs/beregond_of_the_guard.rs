use crate::helpers::*;
use crate::ids::BEREGOND_OF_THE_GUARD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Beregond of the Guard: Whenever Beregond or another Human you control enters, creatures you control get +1/+1 and gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BEREGOND_OF_THE_GUARD, "Beregond of the Guard", "{3}{W}", &["Human", "Soldier"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                // Beregond himself, whatever his types.
                Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::permanent().subtype("Human"),
                ])),
                vec![],
                Effect::seq(vec![
                    pump_team(1, 1),
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control()),
                        Keyword::Vigilance,
                    ),
                ]),
            )
            .with_text("Whenever Beregond or another Human you control enters, creatures you control get +1/+1 and gain vigilance until end of turn."),
        )
}
