use crate::ids::SONG_OF_INSPIRATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Song of Inspiration: Choose up to two target permanent cards in your graveyard. Roll a d20 and add the total mana value of those cards.
// 1—14 | Return those cards to your hand.
// 15+ | Return those cards to your hand. You gain life equal to their total mana value.
pub fn card() -> CardDefinition {
    let total = || Amount::Aggregate {
        over: Objects::EachTarget,
        what: Aggregate::TotalManaValue,
    };
    CardDefinition::instant(SONG_OF_INSPIRATION, "Song of Inspiration", "{3}{G}{G}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&CardType::PERMANENT_TYPES),
            )
            .up_to(Amount::Fixed(2)),
        ],
        Effect::seq(vec![
            Effect::CallAmount {
                name: "total".into(),
                amount: total(),
            },
            // Rules 706.2 / 706.3a.
            Effect::roll_die(
                20,
                vec![
                    (1, 14, Effect::ReturnToHand(Objects::EachTarget)),
                    (
                        15,
                        i32::MAX,
                        Effect::seq(vec![
                            Effect::ReturnToHand(Objects::EachTarget),
                            Effect::GainLife {
                                player: PlayerRef::Controller,
                                amount: Amount::named("total"),
                            },
                        ]),
                    ),
                ],
            )
            .die_modifier(Amount::named("total")),
        ]),
    )
}
