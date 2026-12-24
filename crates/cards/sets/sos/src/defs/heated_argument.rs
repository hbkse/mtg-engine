use crate::ids::HEATED_ARGUMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Heated Argument: Heated Argument deals 6 damage to target creature. You may exile a card from your graveyard. If you do, Heated Argument also deals 2 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEATED_ARGUMENT, "Heated Argument", "{4}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(6, 0),
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_graveyard().you_control(),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::exile(Objects::named("chosen")).named("exiled"),
                    // "If you do": a card was exiled.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("exiled"),
                            n: 1,
                        },
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                            amount: Amount::Fixed(2),
                        },
                    ),
                ])),
            },
        ]),
    )
}
