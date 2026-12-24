use crate::helpers::*;
use crate::ids::MALEVOLENT_HERMIT_BENEVOLENT_GEIST;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Malevolent Hermit: {U}, Sacrifice this creature: Counter target noncreature spell unless its controller pays {3}.
// Disturb {2}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Benevolent Geist: Flying
// Noncreature spells you control can't be countered.
// If Benevolent Geist would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALEVOLENT_HERMIT_BENEVOLENT_GEIST,
        "Malevolent Hermit",
        "{1}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::SacrificeThis],
            vec![TargetSpec::noncreature_spell()],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{3}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
        .with_text("{U}, Sacrifice this creature: Counter target noncreature spell unless its controller pays {3}."),
    )
    .with_ability(Ability::disturb("{2}{U}"))
    .with_back_face(
        CardDefinition::creature(
            MALEVOLENT_HERMIT_BENEVOLENT_GEIST,
            "Benevolent Geist",
            "",
            &["Spirit", "Wizard"],
            2,
            2,
        )
        .with_color_indicator(&[Color::Blue])
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            noncreature_spell().you_control(),
        )))
        .with_ability(exile_instead_of_graveyard()),
    )
}
