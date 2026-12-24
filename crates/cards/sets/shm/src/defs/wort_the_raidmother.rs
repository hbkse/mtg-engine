use crate::helpers::*;
use crate::ids::WORT_THE_RAIDMOTHER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Wort, the Raidmother: When Wort enters, create two 1/1 red and green Goblin Warrior creature tokens.
// Each red or green instant or sorcery spell you cast has conspire. (As you cast the spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose new targets for the copy.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WORT_THE_RAIDMOTHER,
        "Wort, the Raidmother",
        "{4}{R/G}{R/G}",
        &["Goblin", "Shaman"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("shm", token_ids::GOBLIN_WARRIOR),
            2,
        ))
        .with_text(
            "When Wort enters, create two 1/1 red and green Goblin Warrior creature tokens.",
        ),
    )
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell()
            .any_type(&[CardType::Instant, CardType::Sorcery])
            .color(Color::Red)
            .color(Color::Green),
        ability: Box::new(Ability::conspire()),
    }))
}
