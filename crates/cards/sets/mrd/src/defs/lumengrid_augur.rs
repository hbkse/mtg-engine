use crate::helpers::*;
use crate::ids::LUMENGRID_AUGUR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Lumengrid Augur: {1}, {T}: Target player draws a card, then discards a card. If that player discards an artifact card this way, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LUMENGRID_AUGUR, "Lumengrid Augur", "{3}{U}", &["Vedalken", "Wizard"], 2, 2)
.with_ability(Ability::activated(vec![mana("{1}"), Cost::Tap], vec![TargetSpec::player()], Effect::seq(vec![
    Effect::DrawCards { player: PlayerRef::Target(0), count: Amount::Fixed(1) },
    discard_for(1, PlayerRef::Target(0)).named("discarded"),
    Effect::when(Condition::Matches { what: Objects::named("discarded"), filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact) }, Effect::Untap(Objects::This)),
])).with_text("{1}, {T}: Target player draws a card, then discards a card. If that player discards an artifact card this way, untap this creature."))
}
