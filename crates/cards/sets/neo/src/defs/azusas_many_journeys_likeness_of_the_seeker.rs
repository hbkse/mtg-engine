use crate::ids::AZUSAS_MANY_JOURNEYS_LIKENESS_OF_THE_SEEKER;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Azusa's Many Journeys: (As this Saga enters and after your draw step, add a lore counter.)
// I — You may play an additional land this turn.
// II — You gain 3 life.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Likeness of the Seeker: Whenever this creature becomes blocked, untap up to three lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        AZUSAS_MANY_JOURNEYS_LIKENESS_OF_THE_SEEKER,
        "Azusa's Many Journeys",
        "{1}{G}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::this_turn_only(StaticAbility::AdditionalLand),
        )
        .with_text("I — You may play an additional land this turn."),
    )
    .with_ability(
        Ability::chapter(&[2], vec![], Effect::gain_life(3)).with_text("II — You gain 3 life."),
    )
    .with_ability(
        // Rule 712.11a: it returns with its back face up.
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::PutOntoBattlefieldTransformed(Objects::named("exiled")),
            ]),
        )
        .with_text("III — Exile this Saga, then return it to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::creature(
            AZUSAS_MANY_JOURNEYS_LIKENESS_OF_THE_SEEKER,
            "Likeness of the Seeker",
            "",
            &["Human", "Monk"],
            3,
            3,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::Green])
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    by: None,
                },
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                        count: Amount::Fixed(3),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::Untap(Objects::named("chosen")),
                ]),
            )
            .with_text("Whenever this creature becomes blocked, untap up to three lands you control."),
        ),
    )
}
