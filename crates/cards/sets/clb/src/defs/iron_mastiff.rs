use crate::helpers::*;
use crate::ids::IRON_MASTIFF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Iron Mastiff: Whenever this creature attacks, roll a d20 for each player being attacked and ignore all but the highest roll.
// 1—9 | This creature deals damage equal to its power to you.
// 10—19 | This creature deals damage equal to its power to defending player.
// 20 | This creature deals damage equal to its power to each opponent.
pub fn card() -> CardDefinition {
    let deals_its_power = |to: PlayerRef| Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Players(to),
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        },
    };
    CardDefinition::creature(IRON_MASTIFF, "Iron Mastiff", "{4}", &["Dog"], 4, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_attacks(
                // One d20 for each player being attacked: in a two-player
                // game that's one (506.2: the defending player) or, when
                // only planeswalkers or battles are attacked, none.
                Effect::when(
                    one_exists(ObjectFilter::creature().attacking_player(ControllerFilter::Any)),
                    Effect::roll_die(
                        20,
                        vec![
                            (1, 9, deals_its_power(PlayerRef::Controller)),
                            (10, 19, deals_its_power(PlayerRef::DefendingPlayer)),
                            (20, 20, deals_its_power(PlayerRef::EachOpponent)),
                        ],
                    ),
                ),
            )
            .with_text("Whenever this creature attacks, roll a d20 for each player being attacked and ignore all but the highest roll."),
        )
}
