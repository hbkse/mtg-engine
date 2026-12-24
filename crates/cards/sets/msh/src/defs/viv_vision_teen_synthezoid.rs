use crate::helpers::*;
use crate::ids::VIV_VISION_TEEN_SYNTHEZOID;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Viv Vision, Teen Synthezoid: Flying
// Cybernetic Senses — Whenever Viv Vision attacks, draw a card if her power is 4 or greater.
// Power-up — {7}: Put two +1/+1 counters on Viv Vision. (Activate each power-up ability only once. Reduce the cost by her mana cost if she entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIV_VISION_TEEN_SYNTHEZOID,
        "Viv Vision, Teen Synthezoid",
        "{3}",
        &["Robot", "Hero"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        // Not an intervening "if" (rule 603.4): her power is checked as the
        // ability resolves.
        Ability::when_attacks(Effect::when(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature().min_power(4),
            },
            Effect::draw(1),
        ))
        .with_text("Cybernetic Senses — Whenever Viv Vision attacks, draw a card if her power is 4 or greater."),
    )
    .with_ability(
        Ability::power_up(vec![mana("{7}")], vec![], Effect::plus_one_counters_on_self(2))
            .with_text("Power-up — {7}: Put two +1/+1 counters on Viv Vision."),
    )
}
