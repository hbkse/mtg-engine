use crate::helpers::*;
use crate::ids::MIRRORHALL_MIMIC_GHASTLY_MIMICRY;
use mtg_engine_core::ability::{
    Ability, CopyExceptions, Instead, ProposedEvent, StaticAbility, Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Mirrorhall Mimic: You may have this creature enter as a copy of any creature on the battlefield, except it's a Spirit in addition to its other types.
// Disturb {3}{U}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Ghastly Mimicry: Enchant creature
// At the beginning of your upkeep, create a token that's a copy of enchanted creature, except it's a Spirit in addition to its other types.
// If Ghastly Mimicry would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIRRORHALL_MIMIC_GHASTLY_MIMICRY,
        "Mirrorhall Mimic",
        "{3}{U}",
        &["Spirit"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions {
            add_subtypes: strings(&["Spirit"]),
            ..Default::default()
        },
        then: None,
    }))
    .with_ability(Ability::disturb("{3}{U}{U}"))
    .with_back_face(
        CardDefinition::aura(
            MIRRORHALL_MIMIC_GHASTLY_MIMICRY,
            "Ghastly Mimicry",
            "",
            ObjectFilter::creature(),
        )
        .with_color_indicator(&[Color::Blue])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                token_copy(
                    Objects::Attached,
                    CopyExceptions {
                        add_subtypes: strings(&["Spirit"]),
                        ..Default::default()
                    },
                ),
            )
            .with_text("At the beginning of your upkeep, create a token that's a copy of enchanted creature, except it's a Spirit in addition to its other types."),
        )
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).this(),
            },
            instead: Instead::Exile,
        })),
    )
}
