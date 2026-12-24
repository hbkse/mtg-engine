use crate::ids::THALAKOS_DREAMSOWER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thalakos Dreamsower: Shadow (This creature can block or be blocked by only creatures with shadow.)
// You may choose not to untap this creature during your untap step.
// Whenever this creature deals damage to an opponent, tap target creature. That creature doesn't untap during its controller's untap step for as long as this creature remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THALAKOS_DREAMSOWER,
        "Thalakos Dreamsower",
        "{2}{U}",
        &["Thalakos", "Wizard"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    // Rule 502.3.
    .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::doesnt_untap_for_as_long_as(
                    Objects::Target(0),
                    Objects::This,
                    ObjectFilter::permanent().tapped(true),
                ),
            ]),
        )
        .with_text("Whenever this creature deals damage to an opponent, tap target creature. That creature doesn't untap during its controller's untap step for as long as this creature remains tapped."),
    )
}
