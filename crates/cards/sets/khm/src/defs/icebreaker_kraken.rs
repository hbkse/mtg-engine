use crate::ids::ICEBREAKER_KRAKEN;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, ForAsLongAs, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Icebreaker Kraken: Affinity for snow lands (This spell costs {1} less to cast for each snow land you control.)
// When this creature enters, artifacts and creatures target opponent controls don't untap during that player's next untap step.
// Return three snow lands you control to their owner's hand: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    let snow_lands = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .supertype(Supertype::Snow)
    };
    CardDefinition::creature(
        ICEBREAKER_KRAKEN,
        "Icebreaker Kraken",
        "{10}{U}{U}",
        &["Kraken"],
        8,
        8,
    )
    .with_supertype(Supertype::Snow)
    .with_ability(Ability::Affinity(snow_lands().you_control()))
    .with_ability(
        // Rule 611.2c: a rule for that player through their next untap
        // step: whatever artifacts and creatures they control then (the
        // rulings).
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::ThroughNextUntapStep(Some(PlayerRef::Target(0))),
                effect: Box::new(Effect::player_gets(
                    PlayerRef::Target(0),
                    StaticAbility::Restriction {
                        filter: ObjectFilter::permanent()
                            .any_type(&[CardType::Artifact, CardType::Creature])
                            .you_control(),
                        restriction: Restriction::DoesntUntap,
                    },
                )),
            },
        )
        .with_text("When this creature enters, artifacts and creatures target opponent controls don't untap during that player's next untap step."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::return_permanents(snow_lands(), 3)],
            vec![],
            Effect::ReturnToHand(mtg_engine_core::effect::Objects::This),
        )
        .with_text("Return three snow lands you control to their owner's hand: Return this creature to its owner's hand."),
    )
}
