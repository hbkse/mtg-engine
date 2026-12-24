use crate::helpers::cost;
use crate::ids::SPELL_SHRIVEL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spell Shrivel: Devoid (This card has no color.)
// Counter target spell unless its controller pays {4}. If that spell is countered this way, exile it instead of putting it into its owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPELL_SHRIVEL, "Spell Shrivel", "{2}{U}")
        .devoid()
        .spell(
            vec![TargetSpec::spell()],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{4}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::Counter {
                    target: Objects::Target(0),
                    exile_instead: Some(ObjectFilter::spell()),
                })),
            },
        )
}
