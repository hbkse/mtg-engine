use crate::ids::GEMINI_ENGINE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::state::DelayedAt;

// Gemini Engine: Whenever this creature attacks, create a colorless Construct artifact creature token named Twin that's attacking. Its power is equal to this creature's power and its toughness is equal to this creature's toughness. Sacrifice the token at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GEMINI_ENGINE, "Gemini Engine", "{6}", &["Construct"], 3, 4)
.also_type(CardType::Artifact)
.with_ability(Ability::when_attacks(Effect::seq(vec![
    Effect::sized_tokens_pt(CardDefinition::creature_token("Twin", &[], &["Construct"], 0, 0).also_type(CardType::Artifact), Amount::Fixed(1), Amount::Quantity { of: Objects::This, what: Quantity::Power }, Amount::Quantity { of: Objects::This, what: Quantity::Toughness }).named("twin"),
    // Rule 508.4: it enters attacking.
    Effect::PutIntoCombatAttacking(Objects::named("twin")),
    Effect::delayed(DelayedAt::EndOfCombat, Effect::sacrifice(Objects::named("twin"))),
])).with_text("Whenever this creature attacks, create a colorless Construct artifact creature token named Twin that's attacking. Its power is equal to this creature's power and its toughness is equal to this creature's toughness. Sacrifice the token at end of combat."))
}
