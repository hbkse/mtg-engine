use crate::helpers::*;
use crate::ids::ORNATE_KANZASHI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayUntil;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Ornate Kanzashi: {2}, {T}: Target opponent exiles the top card of their library. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ORNATE_KANZASHI, "Ornate Kanzashi", "{5}")
.with_ability(Ability::activated(vec![mana("{2}"), Cost::Tap], vec![TargetSpec::opponent()], Effect::seq(vec![
    Effect::exile(Objects::TopOfLibrary { of: PlayerRef::Target(0), count: Box::new(Amount::Fixed(1)) }).named("exiled"),
    Effect::MayPlay { what: Objects::named("exiled"), choose: None, until: PlayUntil::EndOfTurn, free: false, cast_only: false, terms: Default::default() },
])).with_text("{2}, {T}: Target opponent exiles the top card of their library. You may play that card this turn."))
}
