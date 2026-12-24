use crate::helpers::mana;
use crate::ids::LORE_WEAVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Lore Weaver: Partner with Ley Weaver (When this creature enters, target player may put Ley Weaver into their hand from their library, then shuffle.)
// {5}{U}{U}: Target player draws two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORE_WEAVER,
        "Lore Weaver",
        "{3}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    // Rule 702.124j.
    .partner_with("Ley Weaver")
    .with_ability(
        Ability::activated(
            vec![mana("{5}{U}{U}")],
            vec![TargetSpec::player()],
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
        .with_text("{5}{U}{U}: Target player draws two cards."),
    )
}
