use crate::ids::TREPANATION_BLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Trepanation Blade: Whenever equipped creature attacks, defending player reveals cards from the top of their library until they reveal a land card. The creature gets +1/+0 until end of turn for each card revealed this way. That player puts the revealed cards into their graveyard.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(TREPANATION_BLADE, "Trepanation Blade", "{3}", "{2}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::seq(vec![
                Effect::RevealUntil {
                    player: PlayerRef::DefendingPlayer,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Graveyard,
                    count: None,
                    choose: None,
                },
                Effect::Pump {
                    what: Objects::Triggering,
                    power: Amount::CountEvents {
                        event: EventFilter::new(EventKind::ZoneChange)
                            .from(FilterZone::Library)
                            .to(FilterZone::Graveyard),
                        window: Window::ThisResolution,
                    },
                    toughness: Amount::Fixed(0),
                },
            ]),
        )
        .with_text("Whenever equipped creature attacks, defending player reveals cards from the top of their library until they reveal a land card. The creature gets +1/+0 until end of turn for each card revealed this way. That player puts the revealed cards into their graveyard."),
    )
}
