use crate::helpers::*;
use crate::ids::STORMCHASERS_TALENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stormchaser's Talent: When this Class enters, create a 1/1 blue and red Otter creature token with prowess.
// {3}{U}: Level 2
// When this Class becomes level 2, return target instant or sorcery card from your graveyard to your hand.
// {5}{U}: Level 3
// Whenever you cast an instant or sorcery spell, create a 1/1 blue and red Otter creature token with prowess.
pub fn card() -> CardDefinition {
    let otter = || Effect::create_tokens(token("blb", token_ids::OTTER), 1);
    CardDefinition::class(STORMCHASERS_TALENT, "Stormchaser's Talent", "{U}")
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], otter()).with_text(
                "When this Class enters, create a 1/1 blue and red Otter creature token with prowess.",
            ),
        )
        .class_level(
            2,
            "{3}{U}",
            vec![
                Ability::triggered(
                    Trigger::this_class_becomes_level(2),
                    vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
                    Effect::ReturnToHand(Objects::Target(0)),
                )
                .with_text("When this Class becomes level 2, return target instant or sorcery card from your graveyard to your hand."),
            ],
        )
        .class_level(
            3,
            "{5}{U}",
            vec![
                Ability::triggered(you_cast_instant_or_sorcery(), vec![], otter()).with_text(
                    "Whenever you cast an instant or sorcery spell, create a 1/1 blue and red Otter creature token with prowess.",
                ),
            ],
        )
}
