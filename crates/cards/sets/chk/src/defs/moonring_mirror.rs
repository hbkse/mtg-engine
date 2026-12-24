use crate::ids::MOONRING_MIRROR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Moonring Mirror: Whenever you draw a card, exile the top card of your library face down.
// At the beginning of your upkeep, you may exile all cards from your hand face down. If you do, put all other cards you own exiled with this artifact into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOONRING_MIRROR, "Moonring Mirror", "{5}")
.with_ability(Ability::triggered(Trigger::draws(Who::You, None), vec![],
    Effect::ExileFaceDownWithSource(Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(Amount::Fixed(1)) })).with_text("Whenever you draw a card, exile the top card of your library face down."))
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::Optional { effect: Box::new(Effect::seq(vec![
    // "All other cards": the ones there before (607.2a).
    Effect::Call { name: "others".into(), what: Objects::Matching(ObjectFilter::card_in_exile().exiled_with_source().you_own()) },
    Effect::ExileFaceDownWithSource(Objects::Matching(ObjectFilter::card_in_hand().you_own())),
    Effect::ReturnToHand(Objects::named("others")),
])) }).with_text("At the beginning of your upkeep, you may exile all cards from your hand face down. If you do, put all other cards you own exiled with this artifact into your hand."))
}
