use crate::ids::BARRINS_SPITE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Barrin's Spite: Choose two target creatures controlled by the same player. Their controller chooses and sacrifices one of them. Return the other to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BARRINS_SPITE, "Barrin's Spite", "{2}{U}{B}").spell(
        vec![
            TargetSpec::creature(),
            // Rule 601.2c: "controlled by the same player".
            TargetSpec::creature().same_controller_as(0),
        ],
        Effect::seq(vec![
            // Rules 701.21a / 608.2b: their controller, the only player
            // controlling any, sacrifices one of those still legal.
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::creature().among_targets(),
                count: Amount::Fixed(1),
            }
            .named("sacrificed"),
            // "The other": there's one only once one was sacrificed, and it
            // may be no creature without it (a God's devotion).
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("sacrificed"),
                    n: 1,
                },
                Effect::ReturnToHand(Objects::Matching(ObjectFilter::permanent().among_targets())),
            ),
        ]),
    )
}
