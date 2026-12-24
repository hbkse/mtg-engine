use crate::helpers::*;
use crate::ids::THAUMATIC_COMPASS_SPIRES_OF_ORAZCA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Thaumatic Compass: {3}, {T}: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// At the beginning of your end step, if you control seven or more lands, transform this artifact.
// // Spires of Orazca: (Transforms from Thaumatic Compass.)
// {T}: Add {C}.
// {T}: Untap target attacking creature an opponent controls and remove it from combat.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        THAUMATIC_COMPASS_SPIRES_OF_ORAZCA,
        "Thaumatic Compass",
        "{2}",
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![],
            search_basic_lands(1, CardDestination::Hand),
        )
        .with_text("{3}, {T}: Search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            control_at_least(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
                7,
            ),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("At the beginning of your end step, if you control seven or more lands, transform this artifact."),
    )
    .with_back_face(
        CardDefinition::land(THAUMATIC_COMPASS_SPIRES_OF_ORAZCA, "Spires of Orazca")
            .with_ability(Ability::tap_for_mana(ManaType::Colorless))
            .with_ability(
                Ability::activated(
                    vec![Cost::Tap],
                    vec![TargetSpec::object(
                        ObjectFilter::creature().attacking().opponent_controls(),
                    )],
                    Effect::seq(vec![
                        Effect::Untap(Objects::Target(0)),
                        Effect::RemoveFromCombat(Objects::Target(0)),
                    ]),
                )
                .with_text("{T}: Untap target attacking creature an opponent controls and remove it from combat."),
            ),
    )
}
