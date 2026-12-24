use crate::helpers::*;
use crate::ids::MASTER_OF_THE_WILD_HUNT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Master of the Wild Hunt: At the beginning of your upkeep, create a 2/2 green Wolf creature token.
// {T}: Tap all untapped Wolf creatures you control. Each Wolf tapped this way deals damage equal to its power to target creature. That creature deals damage equal to its power divided as its controller chooses among any number of those Wolves.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_OF_THE_WILD_HUNT,
        "Master of the Wild Hunt",
        "{2}{G}{G}",
        &["Human", "Shaman"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::create_tokens(token("m10", token_ids::WOLF_2_2_GREEN), 1),
        )
        .with_text("At the beginning of your upkeep, create a 2/2 green Wolf creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Matching(
                    ObjectFilter::creature()
                        .subtype("Wolf")
                        .you_control()
                        .tapped(false),
                )).named("tapped"),
                Effect::DealDamage {
                    from: Objects::named("tapped"),
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::DamageSource,
                        what: Quantity::Power,
                    },
                },
                Effect::ChosenBy {
                    chooser: PlayerRef::ControllerOfTarget(0),
                    effect: Box::new(Effect::DivideDamage {
                        from: Objects::Target(0),
                        among: Objects::named("tapped"),
                        amount: Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::Power,
                        },
                    }),
                },
            ]),
        )
        .with_text("{T}: Tap all untapped Wolf creatures you control. Each Wolf tapped this way deals damage equal to its power to target creature. That creature deals damage equal to its power divided as its controller chooses among any number of those Wolves."),
    )
}
