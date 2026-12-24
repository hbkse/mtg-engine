use crate::helpers::*;
use crate::ids::CORPOREAL_PROJECTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Corporeal Projection: Target creature you control gains myriad until end of turn. (Whenever it attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
// Overload {3}{U}{U}{R}{R} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CORPOREAL_PROJECTION, "Corporeal Projection", "{U}{R}")
        .spell(
            vec![TargetSpec::object(creatures_you_control())],
            Effect::gain_ability(Objects::Target(0), Ability::myriad()),
        )
        .with_overload(
            "{3}{U}{U}{R}{R}",
            Effect::gain_ability(
                Objects::Matching(creatures_you_control()),
                Ability::myriad(),
            ),
        )
}
