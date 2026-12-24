use crate::helpers::*;
use crate::ids::DIVINE_SMITE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Divine Smite: Target creature or planeswalker an opponent controls phases out. If that permanent is black, exile it instead. (If it phases out, treat it and anything attached to it as though they don't exist until its controller's next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIVINE_SMITE, "Divine Smite", "{1}{W}").spell(
        vec![TargetSpec::object(
            creature_or_planeswalker().opponent_controls(),
        )],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::permanent().color(Color::Black),
            },
            Effect::exile(Objects::Target(0)),
            Effect::phase_out(Objects::Target(0)),
        ),
    )
}
