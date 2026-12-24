use crate::helpers::*;
use crate::ids::URZAS_ENGINE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Urza's Engine: Trample
// {3}: This creature gains banding until end of turn. (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
// {3}: Attacking creatures banded with this creature gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(URZAS_ENGINE, "Urza's Engine", "{5}", &["Juggernaut"], 1, 5).also_type(CardType::Artifact).with_keywords(&[Keyword::Trample]).with_ability(Ability::activated(vec![mana("{3}")], vec![], Effect::gain_keyword(Objects::This, Keyword::Banding)).with_text("{3}: This creature gains banding until end of turn.")).with_ability(Ability::activated(vec![mana("{3}")], vec![], Effect::gain_keyword(Objects::Matching(ObjectFilter::creature().attacking().banded_with(ObjectFilter::attached_self())), Keyword::Trample)).with_text("{3}: Attacking creatures banded with this creature gain trample until end of turn."))
}
