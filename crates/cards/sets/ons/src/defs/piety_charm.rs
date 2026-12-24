use crate::helpers::*;
use crate::ids::PIETY_CHARM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Piety Charm: Choose one —
// • Destroy target Aura attached to a creature.
// • Target Soldier creature gets +2/+2 until end of turn.
// • Creatures you control gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PIETY_CHARM, "Piety Charm", "{W}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .attached_to(ObjectFilter::creature()),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(creatures_of_type("Soldier"))],
            Effect::pump(0, 2, 2),
        ),
        (
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::Vigilance,
            ),
        ),
    ])
}
