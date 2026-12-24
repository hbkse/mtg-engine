use crate::ids::RAL_ZAREK_GUEST_LECTURER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ral Zarek, Guest Lecturer: +1: Surveil 2.
// −1: Any number of target players each discard a card.
// −2: Return target creature card with mana value 3 or less from your graveyard to the battlefield.
// −7: Flip five coins. Target opponent skips their next X turns, where X is the number of coins that came up heads.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(RAL_ZAREK_GUEST_LECTURER, "Ral Zarek, Guest Lecturer", "{1}{B}{B}", "Ral", 3)
        .legendary()
        .with_ability(Ability::loyalty(1, vec![], Effect::surveil(2)).with_text("+1: Surveil 2."))
        .with_ability(
            Ability::loyalty(
                -1,
                vec![TargetSpec::player().any_number()],
                Effect::Discard {
                    player: PlayerRef::EachTargetPlayer,
                    count: Some(Amount::Fixed(1)),
                },
            )
            .with_text("−1: Any number of target players each discard a card."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(Creature)
                        .you_control()
                        .max_mana_value(3),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("−2: Return target creature card with mana value 3 or less from your graveyard to the battlefield."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::flip_coins(5).named("wins"),
                    Effect::SkipTurns {
                        player: PlayerRef::Target(0),
                        count: Amount::named("wins"),
                    },
                ]),
            )
            .with_text("−7: Flip five coins. Target opponent skips their next X turns, where X is the number of coins that came up heads."),
        )
}
