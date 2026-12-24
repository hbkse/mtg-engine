use crate::helpers::*;
use crate::ids::OLORINS_SEARING_LIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Olórin's Searing Light: Each opponent exiles a creature with the greatest power among creatures that player controls.
// Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, Olórin's Searing Light deals damage to each opponent equal to the power of the creature they exiled.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OLORINS_SEARING_LIGHT, "Olórin's Searing Light", "{2}{R}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::choose_objects(
                    PlayerRef::ThatPlayer,
                    ObjectFilter::creature()
                        .controlled_by_that_player()
                        .greatest_power_among_its_controllers(),
                    1,
                )),
            }
            .named("chosen"),
            Effect::exile(Objects::named("chosen")),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count(instant_or_sorcery_in_your_graveyard()),
                    n: 2,
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    // Rule 608.2h: its power as it last existed on the
                    // battlefield.
                    amount: Amount::Aggregate {
                        over: Objects::named("chosen"),
                        what: Aggregate::TotalPowerAsLastExisted,
                    },
                },
            ),
        ]),
    )
}
