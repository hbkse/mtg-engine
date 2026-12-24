use crate::ids::VIZIER_OF_MANY_FACES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;
// You may have this creature enter as a copy of any creature on the battlefield, except if this creature was embalmed, the token has no mana cost, it's white, and it's a Zombie in addition to its other types.
// Embalm {3}{U}{U} ({3}{U}{U}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Shapeshifter Cleric with no mana cost. Embalm only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIZIER_OF_MANY_FACES,
        "Vizier of Many Faces",
        "{2}{U}{U}",
        &["Shapeshifter", "Cleric"],
        0,
        0,
    )
    // Rules 707.9b / 702.128b: the exceptions apply only to an embalmed
    // token.
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions::default().except_if(
            CopyCountersIf::Embalmed,
            CopyExceptions {
                no_mana_cost: true,
                set_colors: Some(vec![Color::White]),
                add_subtypes: vec!["Zombie".to_string()],
                ..Default::default()
            },
        ),
        then: None,
    }))
    .with_ability(Ability::embalm("{3}{U}{U}"))
}
