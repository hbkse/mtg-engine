use crate::ids::BLOODSOAKED_INSIGHT_SANGUINE_MORASS;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Bloodsoaked Insight: This spell costs {1} less to cast for each 1 life your opponents have lost this turn.
// Target opponent exiles the top three cards of their library. Until the end of your next turn, you may play those cards. If you cast a spell this way, mana of any type can be spent to cast it.
// // Sanguine Morass: This land enters tapped.
// {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        BLOODSOAKED_INSIGHT_SANGUINE_MORASS,
        "Bloodsoaked Insight",
        "{5}{B/R}{B/R}",
    )
    .with_ability(Ability::CostsLessBy(Amount::SumEvents {
        event: EventFilter::life_lost(Who::Opponent),
        window: Window::ThisTurn,
    }))
    .spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Target(0),
                count: Box::new(Amount::Fixed(3)),
            })
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfYourNextTurn,
                free: false,
                cast_only: false,
                // Rule 609.4b.
                terms: PlayTerms {
                    any_mana: true,
                    ..Default::default()
                },
            },
        ]),
    )
    .with_modal_back_face(
        CardDefinition::land(BLOODSOAKED_INSIGHT_SANGUINE_MORASS, "Sanguine Morass")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana_of_choice(&[
                ManaType::Black,
                ManaType::Red,
            ])),
    )
}
