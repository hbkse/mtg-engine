use crate::helpers::*;
use crate::ids::PARAGON_OF_THE_AMESHA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;

// Paragon of the Amesha: First strike
// {W}{U}{B}{R}{G}: Until end of turn, this creature becomes an Angel, gets +3/+3, and gains flying and lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PARAGON_OF_THE_AMESHA, "Paragon of the Amesha", "{2}{W}", &["Human", "Knight"], 2, 2)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            Ability::activated(
                vec![mana("{W}{U}{B}{R}{G}")],
                vec![],
                Effect::seq(vec![
                    // Rule 205.1b: without "in addition to its other types", the
                    // new creature type replaces the old ones.
                    Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            lose_all_creature_types: true,
                            add_subtypes: vec!["Angel".into()],
                            add_abilities: vec![
                                Ability::Keyword(Keyword::Flying),
                                Ability::Keyword(Keyword::Lifelink),
                            ],
                            ..Default::default()
                        }),
                    ),
                    Effect::pump_self(3, 3),
                ]),
            )
            .with_text("{W}{U}{B}{R}{G}: Until end of turn, this creature becomes an Angel, gets +3/+3, and gains flying and lifelink."),
        )
}
