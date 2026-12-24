use crate::helpers::*;
use crate::ids::PROFANE_PROCESSION_TOMB_OF_THE_DUSK_ROSE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Profane Procession: {3}{W}{B}: Exile target creature. Then if there are three or more cards exiled with Profane Procession, transform it.
// // Tomb of the Dusk Rose: (Transforms from Profane Procession.)
// {T}: Add one mana of any color.
// {2}{W}{B}, {T}: Put a creature card exiled with this permanent onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        PROFANE_PROCESSION_TOMB_OF_THE_DUSK_ROSE,
        "Profane Procession",
        "{1}{W}{B}",
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}{B}")],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::ExileWithSource(Objects::Target(0)),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            // Exiled tokens cease to exist (111.7) and don't count.
                            over: Objects::Matching(
                                ObjectFilter::card_in_exile()
                                    .exiled_with_source()
                                    .token(false),
                            ),
                            what: Aggregate::Count,
                        },
                        n: 3,
                    },
                    Effect::Transform(Objects::This),
                ),
            ]),
        )
        .with_text("{3}{W}{B}: Exile target creature. Then if there are three or more cards exiled with Profane Procession, transform it."),
    )
    .with_back_face(
        CardDefinition::land(
            PROFANE_PROCESSION_TOMB_OF_THE_DUSK_ROSE,
            "Tomb of the Dusk Rose",
        )
        .legendary()
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}{B}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_exile()
                            .exiled_with_source()
                            .with_type(mtg_engine_core::card::CardType::Creature),
                        1,
                    ).named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: Some(PlayerRef::Controller),
                        attached_to: None,
                    },
                ]),
            )
            .with_text("{2}{W}{B}, {T}: Put a creature card exiled with this permanent onto the battlefield under your control."),
        ),
    )
}
