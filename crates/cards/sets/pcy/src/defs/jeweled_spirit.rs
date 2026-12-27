use crate::ids::JEWELED_SPIRIT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Jeweled Spirit: Flying
// Sacrifice two lands: This creature gains protection from artifacts or from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    // Rules 118.3 / 602.2b: two costs, two different lands.
    let land = || {
        Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(JEWELED_SPIRIT, "Jeweled Spirit", "{3}{W}{W}", &["Spirit"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![land(), land()],
                vec![],
                // The choice is made on resolution (rule 608.2d).
                Effect::ChoiceOf(vec![
                    Effect::gain_ability(
                        Objects::This,
                        Ability::ProtectionFrom(
                            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                        ),
                    ).worded("Protection from artifacts"),
                    Effect::seq(vec![
                        Effect::ChooseColor,
                        Effect::gain_ability(
                            Objects::This,
                            Ability::ProtectionFrom(
                                ObjectFilter::in_zone(FilterZone::Any).chosen_color(),
                            ),
                        ),
                    ]).worded("Protection from the color of your choice"),
                ]),
            )
            .with_text("Sacrifice two lands: This creature gains protection from artifacts or from the color of your choice until end of turn."),
        )
}
