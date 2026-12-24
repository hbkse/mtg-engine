use crate::ids::PHYREXIAN_PROCESSOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Phyrexian Processor: As this artifact enters, pay any amount of life. {4}, {T}: Create an X/X black Phyrexian Minion creature token, where X is the life paid as this artifact entered.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PHYREXIAN_PROCESSOR, "Phyrexian Processor", "{4}")
        // Rule 607.2g: the two abilities are linked.
        .with_ability(Ability::as_enters_choose(mtg_engine_core::ability::EnterChoiceKind::PayAnyLife))
        .with_ability(
            Ability::activated(
                vec![
                    mtg_engine_core::ability::Cost::Mana(mtg_engine_core::mana::ManaCost::parse("{4}").unwrap()),
                    mtg_engine_core::ability::Cost::Tap,
                ],
                vec![],
                Effect::sized_tokens(
                    CardDefinition::creature_token(
                        "Phyrexian Minion",
                        &[mtg_engine_core::mana::Color::Black],
                        &["Phyrexian", "Minion"],
                        0,
                        0,
                    ),
                    1.into(),
                    mtg_engine_core::effect::Amount::LifePaidAsEntered,
                ),
            )
            .with_text("{4}, {T}: Create an X/X black Phyrexian Minion creature token, where X is the life paid as this artifact entered."),
        )
}
