use crate::helpers::*;
use crate::ids::PRIMAL_BOOST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Primal Boost: Target creature gets +4/+4 until end of turn.
// Cycling {2}{G} ({2}{G}, Discard this card: Draw a card.)
// When you cycle this card, you may have target creature get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PRIMAL_BOOST, "Primal Boost", "{2}{G}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 4, 4))
        .with_ability(Ability::cycling("{2}{G}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![TargetSpec::creature()],
                may(Effect::pump(0, 1, 1)),
            )
            .with_text("When you cycle this card, you may have target creature get +1/+1 until end of turn."),
        )
}
