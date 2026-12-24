use crate::ids::RIMROCK_KNIGHT_BOULDER_RUSH;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rimrock Knight: This creature can't block.
// // Boulder Rush: Target creature gets +2/+0 until end of turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIMROCK_KNIGHT_BOULDER_RUSH,
        "Rimrock Knight",
        "{1}{R}",
        &["Dwarf", "Knight"],
        3,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_adventure(
        CardDefinition::instant(RIMROCK_KNIGHT_BOULDER_RUSH, "Boulder Rush", "{R}")
            .with_subtypes(&["Adventure"])
            .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 0)),
    )
}
