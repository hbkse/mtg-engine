use crate::helpers::*;
use crate::ids::STALKED_RESEARCHER;
use mtg_engine_core::ability::{Ability, Keyword::Defender, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Stalked Researcher: Defender
// Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, this creature can attack this turn as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STALKED_RESEARCHER,
        "Stalked Researcher",
        "{1}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::triggered(
            eerie(),
            vec![],
            Effect::gain_ability(
                Objects::This,
                Ability::Static(StaticAbility::AttackAsThoughNoDefender {
                    filter: ObjectFilter::attached_self(),
                }),
            ),
        )
        .with_text("Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, this creature can attack this turn as though it didn't have defender."),
    )
}
