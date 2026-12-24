use crate::ids::AMBER_PRISON;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Amber Prison: You may choose not to untap this artifact during your untap step.
// {4}, {T}: Tap target artifact, creature, or land. That permanent doesn't untap during its controller's untap step for as long as this artifact remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AMBER_PRISON, "Amber Prison", "{4}")
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{4}").unwrap()), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                    ObjectFilter::creature(),
                    ObjectFilter::permanent().with_type(CardType::Land),
                ]))],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    // Rule 611.2b.
                    Effect::doesnt_untap_for_as_long_as(
                        Objects::Target(0),
                        Objects::This,
                        ObjectFilter::permanent().tapped(true),
                    ),
                ]),
            )
            .with_text("{4}, {T}: Tap target artifact, creature, or land. That permanent doesn't untap during its controller's untap step for as long as this artifact remains tapped."),
        )
}
