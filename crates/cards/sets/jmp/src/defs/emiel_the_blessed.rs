use crate::helpers::*;
use crate::ids::EMIEL_THE_BLESSED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Emiel the Blessed: {3}: Exile another target creature you control, then return it to the battlefield under its owner's control.
// Whenever another creature you control enters, you may pay {G/W}. If you do, put a +1/+1 counter on it. If it's a Unicorn, put two +1/+1 counters on it instead. ({G/W} can be paid with either {G} or {W}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMIEL_THE_BLESSED, "Emiel the Blessed", "{2}{W}{W}", &["Unicorn"], 4, 4)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![TargetSpec::object(creatures_you_control().other())],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ]),
            )
            .with_text("{3}: Exile another target creature you control, then return it to the battlefield under its owner's control."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().other()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{G/W}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::if_else(
                        Condition::Matches {
                            what: Objects::Triggering,
                            filter: ObjectFilter::permanent().subtype("Unicorn"),
                        },
                        plus_one(Objects::Triggering, 2),
                        plus_one(Objects::Triggering, 1),
                    ))),
                    otherwise: None,
                },
            )
            .with_text("Whenever another creature you control enters, you may pay {G/W}. If you do, put a +1/+1 counter on it. If it's a Unicorn, put two +1/+1 counters on it instead. ({G/W} can be paid with either {G} or {W}.)"),
        )
}
