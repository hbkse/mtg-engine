use crate::helpers::*;
use crate::ids::ODDS_ENDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Odds // Ends
// Odds ({U}{R}, Instant): Flip a coin. If it comes up heads, counter target instant or sorcery spell. If it comes up tails, copy that spell and you may choose new targets for the copy.
// Ends ({3}{R}{W}, Instant): Target player sacrifices two attacking creatures of their choice.
pub fn card() -> CardDefinition {
    let id = ODDS_ENDS;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Odds", "{U}{R}").spell(
            vec![TargetSpec::object(instant_or_sorcery_spell())],
            Effect::seq(vec![
                // Rule 705.1: nobody calls it; heads is one win.
                Effect::flip_coins(1).named("wins"),
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: Amount::named("wins"),
                        n: 1,
                    },
                    Effect::counter(0),
                    // Rule 707.10c: you may choose new targets for the copy.
                    Effect::copy_spell(0),
                ),
            ]),
        ),
        CardDefinition::instant(id, "Ends", "{3}{R}{W}").spell(
            vec![TargetSpec::player()],
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature().attacking(),
                count: Amount::Fixed(2),
            },
        ),
    )
}
