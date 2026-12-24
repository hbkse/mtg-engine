use crate::helpers::*;
use crate::ids::GALLIFREY_FALLS_NO_MORE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gallifrey Falls // No More
// Gallifrey Falls ({4}{R}{R}, Instant): Gallifrey Falls deals 4 damage to each creature. If a creature dealt damage this way would die this turn, exile it instead.
// No More ({2}{W}, Instant): Any number of target creatures you control phase out.
// Fuse (You may cast one or both halves of this card from your hand.)
pub fn card() -> CardDefinition {
    let id = GALLIFREY_FALLS_NO_MORE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Gallifrey Falls", "{4}{R}{R}").spell(
            vec![],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature()),
                    amount: Amount::Fixed(4),
                }
                .named("damaged"),
                Effect::exile_instead_of_dying(Objects::Matching(
                    ObjectFilter::creature().among(Objects::named("damaged")),
                )),
            ]),
        ),
        CardDefinition::instant(id, "No More", "{2}{W}")
            .spell(
                vec![TargetSpec::object(creatures_you_control()).any_number()],
                Effect::PhaseOut {
                    what: Objects::EachTarget,
                    cant_phase_in: None,
                },
            )
            .with_keywords(&[Keyword::Fuse]),
    )
}
