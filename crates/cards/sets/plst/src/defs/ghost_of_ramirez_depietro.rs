use crate::ids::GHOST_OF_RAMIREZ_DEPIETRO;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter, TargetSpec};

// Ghost of Ramirez DePietro: Ghost of Ramirez DePietro can't be blocked by creatures with toughness 3 or greater.
// Whenever Ghost of Ramirez DePietro deals combat damage to a player, choose up to one target card in a graveyard that was discarded or put there from a library this turn. Put that card into its owner's hand.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    let card = ObjectFilter::card_in_graveyard;
    CardDefinition::creature(
        GHOST_OF_RAMIREZ_DEPIETRO,
        "Ghost of Ramirez DePietro",
        "{2}{U}",
        &["Spirit", "Pirate"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[mtg_engine_core::ability::Keyword::Partner])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_toughness(3)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            // Rule 400.7: judged as the object the card became there.
            vec![TargetSpec::object(card().any_of(vec![
                card().events_this_turn(EventFilter::discarded(Who::Any), EventRole::Object),
                card().events_this_turn(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Library)
                        .to(FilterZone::Graveyard),
                    EventRole::Object,
                ),
            ]))
            .optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Whenever Ghost of Ramirez DePietro deals combat damage to a player, choose up to one target card in a graveyard that was discarded or put there from a library this turn. Put that card into its owner's hand."),
    )
}
