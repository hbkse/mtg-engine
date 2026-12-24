use crate::helpers::*;
use crate::ids::ELEMENTAL_APPEAL;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Elemental Appeal: Kicker {5} (You may pay an additional {5} as you cast this spell.)
// Create a 7/1 red Elemental creature token with trample and haste. Exile it at the beginning of the next end step. If this spell was kicked, that creature gets +7/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ELEMENTAL_APPEAL, "Elemental Appeal", "{R}{R}{R}{R}")
        .with_ability(Ability::kicker("{5}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("zen", token_ids::ELEMENTAL_7_1_RED), 1)
                    .named("created"),
                // Rule 603.7c: the delayed ability refers to the token created.
                at_next_end_step(Effect::exile(Objects::named("created"))),
                Effect::when(
                    Condition::Kicked,
                    Effect::Pump {
                        what: Objects::named("created"),
                        power: Amount::Fixed(7),
                        toughness: Amount::Fixed(0),
                    },
                ),
            ]),
        )
}
