use crate::helpers::*;
use crate::ids::NIHILOOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nihiloor: When Nihiloor enters, for each opponent, tap up to one untapped creature you control. When you do, gain control of target creature that player controls with power less than or equal to the tapped creature's power for as long as you control Nihiloor.
// Whenever you attack with a creature an opponent owns, you gain 2 life and that player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIHILOOR,
        "Nihiloor",
        "{2}{W}{U}{B}",
        &["Horror"],
        3,
        5,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // One opponent (rule 102.2): one choice.
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: creatures_you_control().tapped(false),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::Tap(Objects::named("chosen")).named("tapped"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("tapped"),
                    n: 1,
                },
                // Rules 603.12 / 608.2b / 608.2h: the tapped creature's
                // power as the target is chosen and as this resolves.
                Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        opponents_creature().max_power_amount(Amount::Quantity {
                            of: Objects::named("tapped"),
                            what: Quantity::Power,
                        }),
                    )],
                    // Rule 611.2b.
                    effect: Box::new(Effect::ForAsLongAs {
                        condition: ForAsLongAs::YouControlSource,
                        effect: Box::new(Effect::GainControl {
                            what: Objects::Target(0),
                            player: PlayerRef::Controller,
                            until_end_of_turn: true,
                        }),
                    }),
                },
            ),
        ]))
        .with_text("When Nihiloor enters, for each opponent, tap up to one untapped creature you control. When you do, gain control of target creature that player controls with power less than or equal to the tapped creature's power for as long as you control Nihiloor."),
    )
    // Rule 508.3c: once for each such creature.
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().owned_by(ControllerFilter::Opponent)),
            vec![],
            Effect::seq(vec![
                Effect::gain_life(2),
                lose(2, PlayerRef::OwnerOf(That::Triggering)),
            ]),
        )
        .with_text("Whenever you attack with a creature an opponent owns, you gain 2 life and that player loses 2 life."),
    )
}
