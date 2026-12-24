use crate::helpers::*;
use crate::ids::KRENKO_BARON_OF_TIN_STREET;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Krenko, Baron of Tin Street: Haste
// {T}, Sacrifice an artifact: Put a +1/+1 counter on each Goblin you control.
// Whenever an artifact is put into a graveyard from the battlefield, you may pay {R}. If you do, create a 1/1 red Goblin creature token. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRENKO_BARON_OF_TIN_STREET,
        "Krenko, Baron of Tin Street",
        "{2}{R}",
        &["Goblin"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(Artifact).you_control()),
            ],
            vec![],
            plus_one_counter(Objects::Matching(
                ObjectFilter::permanent().subtype("Goblin").you_control(),
            )),
        )
        .with_text("{T}, Sacrifice an artifact: Put a +1/+1 counter on each Goblin you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().with_type(Artifact),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{R}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::create_tokens(token("mkm", token_ids::GOBLIN_1_1_RED), 1).named("created"),
                    Effect::gain_keyword(Objects::named("created"), Haste),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever an artifact is put into a graveyard from the battlefield, you may pay {R}. If you do, create a 1/1 red Goblin creature token. It gains haste until end of turn."),
    )
}
