use crate::ids::GOBLIN_LOCKSMITH;
use mtg_engine_core::ability::{Ability, Keyword::Defender, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Goblin Locksmith: Whenever this creature attacks, creatures with defender can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_LOCKSMITH,
        "Goblin Locksmith",
        "{1}{R}",
        &["Goblin", "Rogue"],
        2,
        1,
    )
    .with_ability(
        Ability::when_attacks(
            // Rule 611.2c: a rules change, so it covers creatures that gain
            // defender or arrive later this turn.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature().with_keyword(Defender),
                restriction: Restriction::CantBlock,
            })]),
        )
        .with_text(
            "Whenever this creature attacks, creatures with defender can't block this turn.",
        ),
    )
}
