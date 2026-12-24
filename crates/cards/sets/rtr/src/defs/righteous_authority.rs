use crate::helpers::*;
use crate::ids::RIGHTEOUS_AUTHORITY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Righteous Authority: Enchant creature
// Enchanted creature gets +1/+1 for each card in its controller's hand.
// At the beginning of the draw step of enchanted creature's controller, that player draws an additional card.
pub fn card() -> CardDefinition {
    let hand =
        || count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::ControllerOfAttached));
    CardDefinition::aura(
        RIGHTEOUS_AUTHORITY,
        "Righteous Authority",
        "{3}{W}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: hand(),
        toughness: hand(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::Draw, PlayerRef::ControllerOfAttached),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of the draw step of enchanted creature's controller, that player draws an additional card."),
    )
}
