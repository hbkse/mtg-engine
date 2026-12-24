use crate::ids::VOLCANO_HELLION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Volcano Hellion: This creature has echo {X}, where X is your life total. (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters, it deals an amount of damage of your choice to you and target creature. The damage can't be prevented.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLCANO_HELLION,
        "Volcano Hellion",
        "{2}{R}{R}",
        &["Hellion"],
        6,
        5,
    )
    // Rule 702.30a: an {X} computed as the echo trigger resolves.
    .with_ability(Ability::echo_with(
        ResolutionCost::ManaAmount {
            amount: Amount::LifeOf(PlayerRef::Controller),
        },
        "This creature has echo {X}, where X is your life total.",
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                // Rules 608.2d / 107.1: any amount, no maximum.
                Effect::ChooseNumber { min: 0, max: None },
                // Rule 615.12.
                Effect::DamageCantBePrevented,
                // Rule 120.3: to both at once.
                Effect::damage_at_once(
                    Objects::This,
                    vec![
                        (DamageTo::Players(PlayerRef::Controller), Amount::ChosenNumber),
                        (DamageTo::Target(0), Amount::ChosenNumber),
                    ],
                ),
            ]),
        )
        .with_text("When this creature enters, it deals an amount of damage of your choice to you and target creature. The damage can't be prevented."),
    )
}
