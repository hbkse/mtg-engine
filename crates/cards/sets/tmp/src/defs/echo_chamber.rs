use crate::helpers::*;
use crate::ids::ECHO_CHAMBER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Echo Chamber: {4}, {T}: An opponent chooses target creature they control. Create a token that's a copy of that creature. That token gains haste until end of turn. Exile the token at the beginning of the next end step. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ECHO_CHAMBER, "Echo Chamber", "{4}")
        // Rule 602.2b: the opponent chooses the target as it's activated.
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{4}"), Cost::Tap],
                vec![
                    TargetSpec::object(ObjectFilter::creature().opponent_controls())
                        .of_an_opponents_choice(),
                ],
                Effect::seq(vec![
                    token_copy(Objects::Target(0), Default::default()).named("token"),
                    Effect::gain_keyword(Objects::named("token"), Keyword::Haste),
                    at_next_end_step(Effect::exile(Objects::named("token"))),
                ]),
            )
            .with_text("{4}, {T}: An opponent chooses target creature they control. Create a token that's a copy of that creature. That token gains haste until end of turn. Exile the token at the beginning of the next end step. Activate only as a sorcery."),
        )
}
