use crate::helpers::*;
use crate::ids::DOWSING_DEVICE_GEODE_GROTTO;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dowsing Device: Whenever this artifact or another artifact you control enters, up to one target creature you control gets +1/+0 and gains haste until end of turn. Then transform this artifact if you control four or more artifacts.
// // Geode Grotto: (Transforms from Dowsing Device.)
// {T}: Add {R}.
// {2}{R}, {T}: Until end of turn, target creature gains haste and gets +X/+0, where X is the number of artifacts you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        DOWSING_DEVICE_GEODE_GROTTO,
        "Dowsing Device",
        "{1}{R}",
    )
    .with_ability(
        Ability::triggered(
            // Only "another artifact" is qualified: this one always counts.
            Trigger::enters(
                ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                ]),
            ),
            vec![TargetSpec::object(creatures_you_control()).optional()],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                Effect::when(
                    control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 4),
                    Effect::Transform(Objects::This),
                ),
            ]),
        )
        .with_text("Whenever this artifact or another artifact you control enters, up to one target creature you control gets +1/+0 and gains haste until end of turn. Then transform this artifact if you control four or more artifacts."),
    )
    .with_back_face(
        CardDefinition::land(DOWSING_DEVICE_GEODE_GROTTO, "Geode Grotto")
            .with_subtypes(&["Cave"])
            .with_ability(Ability::tap_for_mana(ManaType::Red))
            .with_ability(
                Ability::activated_sorcery(
                    vec![mana("{2}{R}"), Cost::Tap],
                    vec![TargetSpec::creature()],
                    Effect::seq(vec![
                        Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                        Effect::Pump {
                            what: Objects::Target(0),
                            power: artifacts_you_control(),
                            toughness: Amount::Fixed(0),
                        },
                    ]),
                )
                .with_text("{2}{R}, {T}: Until end of turn, target creature gains haste and gets +X/+0, where X is the number of artifacts you control. Activate only as a sorcery."),
            ),
    )
}
