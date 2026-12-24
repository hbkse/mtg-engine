use crate::helpers::*;
use crate::ids::KOR_SPIRITDANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kor Spiritdancer: This creature gets +2/+2 for each Aura attached to it.
// Whenever you cast an Aura spell, you may draw a card.
pub fn card() -> CardDefinition {
    let auras = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .attached_to(ObjectFilter::attached_self()),
            )),
            2,
        )
    };
    CardDefinition::creature(
        KOR_SPIRITDANCER,
        "Kor Spiritdancer",
        "{1}{W}",
        &["Kor", "Wizard"],
        0,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: auras(),
        toughness: auras(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Aura")),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever you cast an Aura spell, you may draw a card."),
    )
}
