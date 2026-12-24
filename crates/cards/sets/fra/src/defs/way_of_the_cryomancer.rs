use crate::ids::WAY_OF_THE_CRYOMANCER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Way of the Cryomancer: When Way of the Cryomancer enters, empower Jace 5. (Put five loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.") Planeswalkers you control have "[−3]: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WAY_OF_THE_CRYOMANCER, "Way of the Cryomancer", "{2}{U}")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::empower_jace(5))
                .with_text("When Way of the Cryomancer enters, empower Jace 5."),
        )
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .you_control(),
            // Rule 603.7: a delayed trigger (rule 707.10c: new targets
            // may be chosen for the copy).
            ability: Box::new(
                Ability::loyalty(
                    -3,
                    vec![],
                    Effect::Delayed {
                        at: DelayedAt::YouNextCast(
                            ObjectFilter::spell()
                                .any_type(&[CardType::Instant, CardType::Sorcery]),
                        ),
                        effect: Box::new(Effect::copy_spell(Objects::Triggering)), targets: vec![], this_turn: true,
                    },
                )
                .with_text("−3: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy."),
            ),
        }))
}
