use crate::ids::OLD_FAT_SPIDER_CANT_SEE_ME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Hexproof;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::TargetSpec;

// Old Fat Spider Can't See Me: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I — Target creature you control gains hexproof for as long as this Saga remains on the battlefield.
// II — Prevent all damage that would be dealt by up to one target creature for as long as this Saga remains on the battlefield.
// III, IV — Draw a card.
pub fn card() -> CardDefinition {
    // Rule 611.2b: the effects last while the Saga remains on the battlefield.
    let while_saga_remains = |effect: Effect| Effect::ForAsLongAs {
        condition: ForAsLongAs::SourceRemainsOnBattlefield,
        effect: Box::new(effect),
    };
    CardDefinition::saga(
        OLD_FAT_SPIDER_CANT_SEE_ME,
        "Old Fat Spider Can't See Me",
        "{2}{U}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![TargetSpec::creature().you_control()],
            while_saga_remains(Effect::gain_keyword(Objects::Target(0), Hexproof)),
        )
        .with_text("I — Target creature you control gains hexproof for as long as this Saga remains on the battlefield."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![TargetSpec::creature().optional()],
            while_saga_remains(DamageShield::dealt_by(Objects::Target(0)).effect()),
        )
        .with_text("II — Prevent all damage that would be dealt by up to one target creature for as long as this Saga remains on the battlefield."),
    )
    .with_ability(
        Ability::chapter(&[3, 4], vec![], Effect::draw(1)).with_text("III, IV — Draw a card."),
    )
}
