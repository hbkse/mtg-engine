use crate::helpers::*;
use crate::ids::ZOMBIE_MASTER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Zombie Master: Other Zombie creatures have swampwalk. (They can't be blocked as long as defending player controls a Swamp.)
// Other Zombies have "{B}: Regenerate this permanent."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZOMBIE_MASTER,
        "Zombie Master",
        "{1}{B}{B}",
        &["Zombie"],
        2,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature().subtype("Zombie").other(),
        ability: Box::new(Ability::Keyword(Keyword::Swampwalk)),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        // "Other Zombies": any Zombie permanent, not only creatures.
        filter: ObjectFilter::permanent().subtype("Zombie").other(),
        ability: Box::new(
            Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{B}: Regenerate this permanent."),
        ),
    }))
}
