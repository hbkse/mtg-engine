use crate::helpers::*;
use crate::ids::LIBERTY_PRIME_RECHARGED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Liberty Prime, Recharged: Vigilance, trample, haste
// Whenever Liberty Prime attacks or blocks, sacrifice it unless you pay {E}{E} (two energy counters).
// {2}, {T}, Sacrifice an artifact: You get {E}{E} and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIBERTY_PRIME_RECHARGED, "Liberty Prime, Recharged", "{2}{U}{R}{W}", &["Robot"], 8, 8).also_type(CardType::Artifact).legendary().with_keywords(&[Keyword::Vigilance, Keyword::Trample, Keyword::Haste]).with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::this_attacks(), Trigger::Blocks { what: ObjectFilter::attached_self(), each_creature: false, blocked: None }]), vec![], unless_paid(PlayerRef::Controller, ResolutionCost::Energy { amount: Amount::Fixed(2) }, Effect::sacrifice(Objects::This))).with_text("Whenever Liberty Prime attacks or blocks, sacrifice it unless you pay {E}{E} (two energy counters).")).with_ability(Ability::activated(vec![mana("{2}"), Cost::Tap, Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact))], vec![], Effect::seq(vec![Effect::energy(PlayerRef::Controller, 2), Effect::draw(1)])).with_text("{2}, {T}, Sacrifice an artifact: You get {E}{E} and draw a card."))
}
