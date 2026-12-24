use crate::ids::GRAVITY_WELL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Gravity Well: Whenever a creature with flying attacks, it loses flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GRAVITY_WELL, "Gravity Well", "{1}{G}{G}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().with_keyword(Keyword::Flying)),
            vec![],
            // Rule 613.1f: an ability-removing effect.
            Effect::until_end_of_turn(
                Objects::Triggering,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Flying],
                    ..Default::default()
                }),
            ),
        )
        .with_text("Whenever a creature with flying attacks, it loses flying until end of turn."),
    )
}
