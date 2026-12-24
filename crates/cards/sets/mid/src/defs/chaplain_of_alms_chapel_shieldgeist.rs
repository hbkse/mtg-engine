use crate::helpers::*;
use crate::ids::CHAPLAIN_OF_ALMS_CHAPEL_SHIELDGEIST;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Chaplain of Alms: First strike
// Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
// Disturb {3}{W} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Chapel Shieldgeist: Flying, first strike
// Each creature you control has ward {1}. (Whenever it becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
// If Chapel Shieldgeist would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAPLAIN_OF_ALMS_CHAPEL_SHIELDGEIST,
        "Chaplain of Alms",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::ward("{1}", 0))
    .with_ability(Ability::disturb("{3}{W}"))
    .with_back_face(
        CardDefinition::creature(
            CHAPLAIN_OF_ALMS_CHAPEL_SHIELDGEIST,
            "Chapel Shieldgeist",
            "",
            &["Spirit", "Cleric"],
            2,
            1,
        )
        .with_color_indicator(&[Color::White])
        .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control(),
            ability: Box::new(Ability::ward("{1}", 0)),
        }))
        .with_ability(exile_instead_of_graveyard()),
    )
}
