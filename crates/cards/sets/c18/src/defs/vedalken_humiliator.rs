use crate::helpers::*;
use crate::ids::VEDALKEN_HUMILIATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;

// Vedalken Humiliator: Metalcraft — Whenever this creature attacks, if you control three or more artifacts, creatures your opponents control lose all abilities and have base power and toughness 1/1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VEDALKEN_HUMILIATOR, "Vedalken Humiliator", "{3}{U}", &["Vedalken", "Wizard"], 3, 4).with_ability(
        // Rule 603.4: an intervening "if". Rule 611.2c: the creatures are
        // fixed as this resolves (the ruling).
        Ability::triggered_if(
            Trigger::this_attacks(),
            metalcraft(),
            vec![],
            Effect::until_end_of_turn(
                Objects::Matching(opponents_creatures()),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_all_abilities: true,
                    set_base_pt: Some((1, 1)),
                    ..Default::default()
                }),
            ),
        )
        .with_text("Metalcraft — Whenever this creature attacks, if you control three or more artifacts, creatures your opponents control lose all abilities and have base power and toughness 1/1 until end of turn."),
    )
}
