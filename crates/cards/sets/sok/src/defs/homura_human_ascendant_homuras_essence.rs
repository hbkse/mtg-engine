use crate::helpers::*;
use crate::ids::HOMURA_HUMAN_ASCENDANT_HOMURAS_ESSENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Homura, Human Ascendant: Homura can't block.
// When Homura dies, return it to the battlefield flipped.
// // Homura's Essence: Creatures you control get +2/+2 and have flying and "{R}: This creature gets +1/+0 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOMURA_HUMAN_ASCENDANT_HOMURAS_ESSENCE,
        "Homura, Human Ascendant",
        "{4}{R}{R}",
        &["Human", "Monk"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::when_dies(Effect::PutOntoBattlefieldFlipped(Objects::This))
            .with_text("When Homura dies, return it to the battlefield flipped."),
    )
    .flips_into(
        CardDefinition::enchantment(
            HOMURA_HUMAN_ASCENDANT_HOMURAS_ESSENCE,
            "Homura's Essence",
            "",
        )
        .legendary()
        .with_ability(Ability::anthem(creatures_you_control(), 2, 2))
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Flying))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control(),
            ability: Box::new(
                Ability::activated(
                    vec![mana("{R}")],
                    vec![],
                    Effect::Pump {
                        what: Objects::This,
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(0),
                    },
                )
                .with_text("{R}: This creature gets +1/+0 until end of turn."),
            ),
        })),
    )
}
