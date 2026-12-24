use crate::ids::TICKET_BOOTH_TUNNEL_OF_HATE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ticket Booth // Tunnel of Hate
// Ticket Booth: When you unlock this door, manifest dread.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Tunnel of Hate: Whenever you attack, target attacking creature gains double strike until end of turn.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = TICKET_BOOTH_TUNNEL_OF_HATE;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Ticket Booth", "{2}{R}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(Trigger::unlocks_this_door(), vec![], Effect::manifest_dread())
                    .with_text("When you unlock this door, manifest dread."),
            ),
        CardDefinition::enchantment(id, "Tunnel of Hate", "{4}{R}{R}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::attack(Who::You, 1),
                    vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                    Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
                )
                .with_text("Whenever you attack, target attacking creature gains double strike until end of turn."),
            ),
    )
}
