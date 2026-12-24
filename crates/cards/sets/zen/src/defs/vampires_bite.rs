use crate::ids::VAMPIRES_BITE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Vampire's Bite: Kicker {2}{B} (You may pay an additional {2}{B} as you cast this spell.)
// Target creature gets +3/+0 until end of turn. If this spell was kicked, that creature gains lifelink until end of turn. (Damage dealt by the creature also causes its controller to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(VAMPIRES_BITE, "Vampire's Bite", "{B}")
        .with_ability(Ability::kicker("{2}{B}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 3, 0),
                Effect::when(
                    Condition::Kicked,
                    Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
                ),
            ]),
        )
}
