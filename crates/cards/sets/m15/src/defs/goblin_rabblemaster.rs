use crate::helpers::*;
use crate::ids::GOBLIN_RABBLEMASTER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Goblin Rabblemaster: Other Goblin creatures you control attack each combat if able.
// At the beginning of combat on your turn, create a 1/1 red Goblin creature token with haste.
// Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking Goblin.
pub fn card() -> CardDefinition {
    // Scryfall's Goblin token has no haste; this one is made as the text
    // describes it (rule 111.4), so it stays inline.
    let goblin = CardDefinition::creature_token("Goblin", &[Color::Red], &["Goblin"], 1, 1)
        .with_keywords(&[Keyword::Haste]);
    CardDefinition::creature(
        GOBLIN_RABBLEMASTER,
        "Goblin Rabblemaster",
        "{2}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: creatures_you_control().subtype("Goblin").other(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::create_tokens(goblin, 1),
        )
        .with_text("At the beginning of combat on your turn, create a 1/1 red Goblin creature token with haste."),
    )
    .with_ability(
        // Rule 608.2h: the number is counted as the ability resolves.
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: count(
                ObjectFilter::permanent()
                    .subtype("Goblin")
                    .attacking()
                    .other(),
            ),
            toughness: Amount::Fixed(0),
        })
        .with_text("Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking Goblin."),
    )
}
