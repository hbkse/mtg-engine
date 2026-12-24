use crate::ids::BEDECK_BEDAZZLE;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Bedeck // Bedazzle
// Bedeck ({B/R}{B/R}, Instant): Target creature gets +3/-3 until end of turn.
// Bedazzle ({4}{B}{R}, Instant): Destroy target nonbasic land. Bedazzle deals 2 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    let id = BEDECK_BEDAZZLE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Bedeck", "{B/R}{B/R}")
            .spell(vec![TargetSpec::creature()], Effect::pump(0, 3, -3)),
        CardDefinition::instant(id, "Bedazzle", "{4}{B}{R}").spell(
            vec![
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .not_supertype(Supertype::Basic),
                ),
                TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                    TargetFilter::Player(ControllerFilter::Opponent),
                    TargetFilter::Object(
                        ObjectFilter::permanent().with_type(CardType::Planeswalker),
                    ),
                ]))
                .separate_word(),
            ],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::damage(2, 1),
            ]),
        ),
    )
}
