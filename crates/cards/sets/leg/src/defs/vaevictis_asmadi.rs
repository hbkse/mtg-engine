use crate::helpers::*;
use crate::ids::VAEVICTIS_ASMADI;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Vaevictis Asmadi: Flying
// At the beginning of your upkeep, sacrifice Vaevictis Asmadi unless you pay {B}{R}{G}.
// {B}: Vaevictis Asmadi gets +1/+0 until end of turn.
// {R}: Vaevictis Asmadi gets +1/+0 until end of turn.
// {G}: Vaevictis Asmadi gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAEVICTIS_ASMADI,
        "Vaevictis Asmadi",
        "{2}{B}{B}{R}{R}{G}{G}",
        &["Elder", "Dragon"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{B}{R}{G}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text(
            "At the beginning of your upkeep, sacrifice Vaevictis Asmadi unless you pay {B}{R}{G}.",
        ),
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 0))
            .with_text("{B}: Vaevictis Asmadi gets +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: Vaevictis Asmadi gets +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::activated(vec![mana("{G}")], vec![], Effect::pump_self(1, 0))
            .with_text("{G}: Vaevictis Asmadi gets +1/+0 until end of turn."),
    )
}
