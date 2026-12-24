use crate::ids::MASS_DIMINISH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Mass Diminish: Until your next turn, creatures target player controls have base power and toughness 1/1.
// Flashback {3}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MASS_DIMINISH, "Mass Diminish", "{1}{U}")
        .with_ability(Ability::flashback("{3}{U}"))
        .spell(
            vec![TargetSpec::player()],
            // Rule 611.2c: only the creatures the player controls as it resolves.
            Effect::UntilYourNextTurn(Box::new(Effect::until_end_of_turn(
                Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_base_pt: Some((1, 1)),
                    ..Default::default()
                }),
            ))),
        )
}
