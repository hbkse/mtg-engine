use crate::ids::TYRANT_OF_DISCORD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tyrant of Discord: When this creature enters, target opponent chooses a permanent they control at random and sacrifices it. If a nonland permanent is sacrificed this way, repeat this process.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TYRANT_OF_DISCORD, "Tyrant of Discord", "{4}{R}{R}{R}", &["Elemental"], 7, 7)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::RepeatWhile {
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseAtRandom {
                            among: Objects::Matching(
                                ObjectFilter::permanent().controlled_by_target(0),
                            ),
                            filter: ObjectFilter::permanent().controlled_by_target(0),
                            count: 1,
                        }.named("chosen"),
                        Effect::its_controller_sacrifices(Objects::named("chosen")),
                    ])),
                    condition: Condition::Matches {
                        what: Objects::named("chosen"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                    },
                },
            )
            .with_text("When this creature enters, target opponent chooses a permanent they control at random and sacrifices it. If a nonland permanent is sacrificed this way, repeat this process."),
        )
}
