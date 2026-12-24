use crate::helpers::*;
use crate::ids::SARKHAN_DRAGON_ASCENDANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sarkhan, Dragon Ascendant: When Sarkhan enters, you may behold a Dragon. If you do, create a Treasure token. (To behold a Dragon, choose a Dragon you control or reveal a Dragon card from your hand.)
// Whenever a Dragon you control enters, put a +1/+1 counter on Sarkhan. Until end of turn, Sarkhan becomes a Dragon in addition to his other types and gains flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SARKHAN_DRAGON_ASCENDANT,
        "Sarkhan, Dragon Ascendant",
        "{1}{R}",
        &["Human", "Druid"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Behold {
                filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Dragon"),
            },
            then: Some(Box::new(Effect::create_tokens(
                token("tdm", token_ids::TREASURE),
                1,
            ))),
            otherwise: None,
        })
        .with_text("When Sarkhan enters, you may behold a Dragon. If you do, create a Treasure token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Dragon").you_control()),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_subtypes: vec!["Dragon".to_string()],
                        add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            ]),
        )
        .with_text("Whenever a Dragon you control enters, put a +1/+1 counter on Sarkhan. Until end of turn, Sarkhan becomes a Dragon in addition to his other types and gains flying."),
    )
}
