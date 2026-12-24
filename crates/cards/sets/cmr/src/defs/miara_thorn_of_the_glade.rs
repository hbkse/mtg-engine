use crate::helpers::*;
use crate::ids::MIARA_THORN_OF_THE_GLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Miara, Thorn of the Glade: Whenever Miara or another Elf you control dies, you may pay {1} and 1 life. If you do, draw a card.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIARA_THORN_OF_THE_GLADE,
        "Miara, Thorn of the Glade",
        "{1}{B}",
        &["Elf", "Scout"],
        1,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(
        Ability::triggered(
            // Miara herself, an Elf or not, or any other Elf.
            Trigger::dies(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().you_control().subtype("Elf"),
            ])),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 1,
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever Miara or another Elf you control dies, you may pay {1} and 1 life. If you do, draw a card."),
    )
}
