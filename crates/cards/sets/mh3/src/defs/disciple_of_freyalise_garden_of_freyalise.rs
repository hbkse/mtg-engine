use crate::helpers::*;
use crate::ids::DISCIPLE_OF_FREYALISE_GARDEN_OF_FREYALISE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::mana::ManaType;

// Disciple of Freyalise: When this creature enters, you may sacrifice another creature. If you do, you gain X life and draw X cards, where X is that creature's power.
// // Garden of Freyalise: As this land enters, you may pay 3 life. If you don't, it enters tapped.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    // "That creature's power": as it last existed on the battlefield (rule
    // 608.2h).
    let power = || Amount::Quantity {
        of: Objects::named("paid"),
        what: Quantity::Power,
    };
    CardDefinition::creature(
        DISCIPLE_OF_FREYALISE_GARDEN_OF_FREYALISE,
        "Disciple of Freyalise",
        "{3}{G}{G}{G}",
        &["Elf", "Druid"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: creatures_you_control().other(),
            },
            then: Some(Box::new(Effect::seq(vec![
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: power(),
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: power(),
                },
            ]))),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice another creature. If you do, you gain X life and draw X cards, where X is that creature's power."),
    )
    .with_modal_back_face(
        CardDefinition::land(DISCIPLE_OF_FREYALISE_GARDEN_OF_FREYALISE, "Garden of Freyalise")
            .with_ability(Ability::as_enters_choose(
                EnterChoiceKind::PayLifeOrEnterTapped(3),
            ))
            .with_ability(Ability::tap_for_mana(ManaType::Green)),
    )
}
