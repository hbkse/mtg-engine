use crate::ids::HARSH_JUDGMENT;
use mtg_engine_core::ability::{
    Ability, EnterChoiceKind, Instead, ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Harsh Judgment: As this enchantment enters, choose a color.
// If an instant or sorcery spell of the chosen color would deal damage to you, it deals that damage to its controller instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HARSH_JUDGMENT, "Harsh Judgment", "{2}{W}{W}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        // Rule 614.9: a redirection, not prevention.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::damage_to_player(
                Who::You,
                Some(
                    ObjectFilter::spell()
                        .any_type(&[CardType::Instant, CardType::Sorcery])
                        .chosen_color(),
                ),
                None,
            ),
            instead: Instead::RedirectToSourcesController,
        }))
}
