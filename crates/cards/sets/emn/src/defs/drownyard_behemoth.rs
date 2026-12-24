use crate::helpers::*;
use crate::ids::DROWNYARD_BEHEMOTH;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;

// Drownyard Behemoth: Flash (You may cast this spell any time you could cast an instant.)
// Emerge {7}{U} (You may cast this spell by sacrificing a creature and paying the emerge cost reduced by that creature's mana value.)
// This creature has hexproof as long as it entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROWNYARD_BEHEMOTH,
        "Drownyard Behemoth",
        "{9}",
        &["Eldrazi", "Crab"],
        5,
        7,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::emerge("{7}{U}"))
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().entered_zone_this_turn(),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        },
    ))
}
