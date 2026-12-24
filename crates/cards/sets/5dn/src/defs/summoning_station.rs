use crate::ids::SUMMONING_STATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Summoning Station: {T}: Create a 2/2 colorless Pincher creature token.
// Whenever an artifact is put into a graveyard from the battlefield, you may untap this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SUMMONING_STATION, "Summoning Station", "{7}")
.with_ability(Ability::activated(vec![Cost::Tap], vec![], Effect::create_tokens(CardDefinition::creature_token("Pincher", &[], &["Pincher"], 2, 2), 1)).with_text("{T}: Create a 2/2 colorless Pincher creature token."))
.with_ability(Ability::triggered(Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().with_type(CardType::Artifact),
                FilterZone::Battlefield,
            ), vec![], Effect::Optional {
                effect: Box::new(Effect::Untap(Objects::This)),
            }).with_text("Whenever an artifact is put into a graveyard from the battlefield, you may untap this artifact."))
}
