use crate::ids::AJANI_VENGEANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Ajani Vengeant: +1: Target permanent doesn't untap during its controller's next untap step.
// −2: Ajani deals 3 damage to any target and you gain 3 life.
// −7: Destroy all lands target player controls.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(AJANI_VENGEANT, "Ajani Vengeant", "{2}{R}{W}", "Ajani", 3)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
            )
            .with_text(
                "+1: Target permanent doesn't untap during its controller's next untap step.",
            ),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![TargetSpec::any_target()],
                Effect::seq(vec![Effect::damage(3, 0), Effect::gain_life(3)]),
            )
            .with_text("−2: Ajani deals 3 damage to any target and you gain 3 life."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![TargetSpec::player()],
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .controlled_by(ControllerFilter::TargetPlayer(0)),
                )),
            )
            .with_text("−7: Destroy all lands target player controls."),
        )
}
