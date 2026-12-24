use crate::helpers::*;
use crate::ids::KYOKI_SANITYS_ECLIPSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Kyoki, Sanity's Eclipse: Whenever you cast a Spirit or Arcane spell, target opponent exiles a card from their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KYOKI_SANITYS_ECLIPSE, "Kyoki, Sanity's Eclipse", "{4}{B}{B}", &["Demon", "Spirit"], 6, 4)
.legendary()
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![TargetSpec::opponent()], Effect::ChooseCards {
                chooser: PlayerRef::Target(0),
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand(),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            }).with_text("Whenever you cast a Spirit or Arcane spell, target opponent exiles a card from their hand."))
}
