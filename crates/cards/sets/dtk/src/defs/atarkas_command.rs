use crate::helpers::*;
use crate::ids::ATARKAS_COMMAND;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Atarka's Command: Choose two —
// • Your opponents can't gain life this turn.
// • Atarka's Command deals 3 damage to each opponent.
// • You may put a land card from your hand onto the battlefield.
// • Creatures you control get +1/+1 and gain reach until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ATARKAS_COMMAND, "Atarka's Command", "{R}{G}").modal_choose(
        2,
        false,
        vec![
            (
                vec![],
                Effect::grant_player_abilities_to(
                    PlayerRef::EachOpponent,
                    vec![Ability::Static(StaticAbility::cant_gain_life(Who::You))],
                ),
            ),
            (
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: Amount::Fixed(3),
                },
            ),
            (
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            ObjectFilter::card_in_hand().with_type(CardType::Land),
                            1,
                        )
                        .named("chosen"),
                        Effect::put_onto_battlefield(Objects::named("chosen")),
                    ])),
                },
            ),
            (
                vec![],
                Effect::seq(vec![
                    Effect::call("remembered", Objects::Matching(creatures_you_control())),
                    Effect::Pump {
                        what: Objects::named("remembered"),
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(1),
                    },
                    Effect::gain_keyword(Objects::named("remembered"), Keyword::Reach),
                ]),
            ),
        ],
    )
}
