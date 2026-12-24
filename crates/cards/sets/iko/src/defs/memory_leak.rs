use crate::ids::MEMORY_LEAK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Memory Leak: Target opponent reveals their hand. You choose a nonland card from that player's graveyard or hand and exile it.
// Cycling {1}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MEMORY_LEAK, "Memory Leak", "{2}{B}")
        .with_ability(Ability::cycling("{1}"))
        .spell(
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Several(vec![
                    CardSource::HandOf(PlayerRef::Target(0)),
                    CardSource::GraveyardOf(PlayerRef::Target(0)),
                ]),
                filter: ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
}
