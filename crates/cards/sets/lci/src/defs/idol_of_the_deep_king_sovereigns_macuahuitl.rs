use crate::helpers::*;
use crate::ids::IDOL_OF_THE_DEEP_KING_SOVEREIGNS_MACUAHUITL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Idol of the Deep King: Flash
// When this artifact enters, it deals 2 damage to any target.
// Craft with artifact {2}{R} ({2}{R}, Exile this artifact, Exile another artifact you control or an artifact card from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Sovereign's Macuahuitl: When this Equipment enters, attach it to target creature you control.
// Equipped creature gets +2/+0.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        IDOL_OF_THE_DEEP_KING_SOVEREIGNS_MACUAHUITL,
        "Idol of the Deep King",
        "{2}{R}",
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("When this artifact enters, it deals 2 damage to any target."),
    )
    .with_ability(craft_with("artifact", CardType::Artifact, "{2}{R}"))
    .with_back_face(
        CardDefinition::equipment(
            IDOL_OF_THE_DEEP_KING_SOVEREIGNS_MACUAHUITL,
            "Sovereign's Macuahuitl",
            "",
            "{2}",
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0)),
    )
}
