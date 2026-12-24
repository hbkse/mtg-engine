use crate::helpers::*;
use crate::ids::CRAWLING_BARRENS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::state::ContinuousEffectKind;

// Crawling Barrens: {T}: Add {C}. {4}: Put two +1/+1 counters on this land. Then you may have it become a 0/0 Elemental creature until end of turn. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(CRAWLING_BARRENS, "Crawling Barrens")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(Ability::activated(
            vec![mana("{4}")],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(2),
                Effect::Optional {
                    effect: Box::new(Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![Creature],
                            add_subtypes: strings(&["Elemental"]),
                            set_base_pt: Some((0, 0)),
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    }),
                },
            ]),
        ).with_text("{4}: Put two +1/+1 counters on this land. Then you may have it become a 0/0 Elemental creature until end of turn. It's still a land."))
}
