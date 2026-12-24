use crate::ids::NEPHALIA_ACADEMY;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Nephalia Academy: If a spell or ability an opponent controls causes you to discard a card, you may reveal that card and put it on top of your library instead of putting it anywhere else.
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(NEPHALIA_ACADEMY, "Nephalia Academy")
        // Rules 614.1a / 701.20a.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Discarded {
                what: ObjectFilter::in_zone(FilterZone::Any),
                by_opponent: true,
            },
            instead: Instead::MayPutOnTopOfLibrary { reveal: true },
        }))
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
}
