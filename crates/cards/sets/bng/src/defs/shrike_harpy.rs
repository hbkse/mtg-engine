use crate::ids::SHRIKE_HARPY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shrike Harpy: Flying
// Tribute 2 (As this creature enters, an opponent of your choice may put two +1/+1 counters on it.)
// When this creature enters, if tribute wasn't paid, target opponent sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHRIKE_HARPY, "Shrike Harpy", "{3}{B}{B}", &["Harpy"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::tribute(2))
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::tribute_not_paid(),
                vec![TargetSpec::opponent()],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("When this creature enters, if tribute wasn't paid, target opponent sacrifices a creature of their choice."),
        )
}
