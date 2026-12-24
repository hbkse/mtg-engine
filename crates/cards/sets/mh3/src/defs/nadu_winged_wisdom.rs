use crate::helpers::*;
use crate::ids::NADU_WINGED_WISDOM;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Nadu, Winged Wisdom: Flying
// Creatures you control have "Whenever this creature becomes the target of a spell or ability, reveal the top card of your library. If it's a land card, put it onto the battlefield. Otherwise, put it into your hand. This ability triggers only twice each turn."
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        NADU_WINGED_WISDOM,
        "Nadu, Winged Wisdom",
        "{1}{G}{U}",
        &["Bird", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    // Each creature has its own instance, which triggers twice each turn
    // (rule 603.2h).
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control(),
        ability: Box::new(
            Ability::triggered(
                Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
                vec![],
                Effect::seq(vec![
                    Effect::Reveal(top()),
                    Effect::if_else(
                        Condition::Matches {
                            what: top(),
                            filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                        },
                        Effect::put_onto_battlefield(top()),
                        Effect::ReturnToHand(top()),
                    ),
                ]),
            )
            .triggers_only_times_each_turn(2)
            .with_text("Whenever this creature becomes the target of a spell or ability, reveal the top card of your library. If it's a land card, put it onto the battlefield. Otherwise, put it into your hand. This ability triggers only twice each turn."),
        ),
    }))
}
