use crate::ids::HALL_OF_GEMSTONE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Hall of Gemstone: At the beginning of each player's upkeep, that player chooses a color. Until end of turn, lands tapped for mana produce mana of the chosen color instead of any other color.
pub fn card() -> CardDefinition {
    let turn_to = |c: Color| {
        Effect::when(
            Condition::ChosenColorIs(c),
            Effect::this_turn_only(StaticAbility::Replace {
                event: ProposedEvent::tapped_for_mana(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )
                .colored_mana_only(),
                instead: Instead::ProducesType {
                    options: vec![ManaType::from_color(c)],
                    amount: None,
                },
            }),
        )
    };
    CardDefinition::enchantment(HALL_OF_GEMSTONE, "Hall of Gemstone", "{1}{G}{G}")
        .with_supertype(Supertype::World)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::seq(
                    std::iter::once(Effect::ChosenBy {
                        chooser: PlayerRef::ActivePlayer,
                        effect: Box::new(Effect::ChooseColor),
                    })
                    .chain(Color::ALL.map(turn_to))
                    .collect(),
                ),
            )
            .with_text("At the beginning of each player's upkeep, that player chooses a color. Until end of turn, lands tapped for mana produce mana of the chosen color instead of any other color."),
        )
}
