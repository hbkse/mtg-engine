use crate::ids::ACADEMY_LOREMASTER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Academy Loremaster: At the beginning of each player's draw step, that player may draw an additional card. If they do, spells they cast this turn cost {2} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACADEMY_LOREMASTER,
        "Academy Loremaster",
        "{U}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(
        // "that player may" is their choice (608.2d).
        Ability::triggered(
            Trigger::step_begins(Step::Draw, Who::Any),
            vec![],
            Effect::ChosenBy {
                chooser: PlayerRef::Triggering,
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::DrawCards {
                            player: PlayerRef::Triggering,
                            count: Amount::Fixed(1),
                        },
                        // Rules 113.1b / 611.2c: an ability that player has
                        // this turn ("you" in it is that player), covering
                        // every spell they cast.
                        Effect::grant_player_abilities_to(
                            PlayerRef::Triggering,
                            vec![Ability::Static(StaticAbility::CostIncrease {
                                spells: ObjectFilter::spell().you_control(),
                                amount: 2,
                            })],
                        ),
                    ])),
                }),
            },
        )
        .with_text("At the beginning of each player's draw step, that player may draw an additional card. If they do, spells they cast this turn cost {2} more to cast."),
    )
}
