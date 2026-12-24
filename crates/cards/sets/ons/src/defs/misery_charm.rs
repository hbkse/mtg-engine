use crate::helpers::*;
use crate::ids::MISERY_CHARM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Misery Charm: Choose one —
// • Destroy target Cleric.
// • Return target Cleric card from your graveyard to your hand.
// • Target player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MISERY_CHARM, "Misery Charm", "{B}").modal(vec![
        (
            vec![TargetSpec::object(of_type("Cleric"))],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .subtype("Cleric"),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        (vec![TargetSpec::player()], lose(2, PlayerRef::Target(0))),
    ])
}
