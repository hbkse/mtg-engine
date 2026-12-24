use crate::ids::CURSE_OF_UNBINDING;
use mtg_engine_core::Name;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, RestDestination};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Curse of Unbinding: Enchant player
// At the beginning of enchanted player's upkeep, that player reveals cards from the top of their library until they reveal a creature card. Put that card onto the battlefield under your control. That player puts the rest of the revealed cards into their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_UNBINDING,
        "Curse of Unbinding",
        "{6}{U}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::Upkeep, PlayerRef::EnchantedPlayer),
            vec![],
            Effect::seq(vec![
                Effect::RevealUntil {
                    player: PlayerRef::EnchantedPlayer,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    count: None,
                    choose: None,
                }
                .named("found"),
                Effect::put_onto_battlefield(Objects::named("found")),
                Effect::PutIntoGraveyard(Objects::Matching(
                    ObjectFilter::card_in_library()
                        .for_any_player()
                        .among(Objects::Called(Name::ALL_REVEALED))
                        .other_than(Objects::named("found")),
                )),
            ]),
        )
        .with_text("At the beginning of enchanted player's upkeep, that player reveals cards from the top of their library until they reveal a creature card. Put that card onto the battlefield under your control. That player puts the rest of the revealed cards into their graveyard."),
    )
}
