use crate::ids::ULTIMATE_MAGIC_METEOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Ultimate Magic: Meteor: Ultimate Magic: Meteor deals 7 damage to each creature. If this spell was cast from exile, for each opponent, choose an artifact or land that player controls. Destroy the chosen permanents.
// Foretell {5}{R} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ULTIMATE_MAGIC_METEOR, "Ultimate Magic: Meteor", "{5}{R}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature()),
                    amount: Amount::Fixed(7),
                },
                Effect::when(
                    // Rule 601.2a: the zone it was cast from.
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::spell().cast_from(FilterZone::Exile),
                    },
                    Effect::seq(vec![
                        // Not targets: you choose as it resolves (608.2d).
                        Effect::ForEachPlayer {
                            players: PlayerRef::EachOpponent,
                            effect: Box::new(Effect::ChooseObjects {
                                chooser: PlayerRef::Controller,
                                filter: ObjectFilter::permanent()
                                    .any_type(&[CardType::Artifact, CardType::Land])
                                    .controlled_by(ControllerFilter::ThatPlayer),
                                count: Amount::Fixed(1),
                                add_to_chosen: true,
                                per_type: false,
                                up_to: false,
                                together: vec![],
                            }),
                        }
                        .named("chosen"),
                        Effect::Destroy(Objects::named("chosen")),
                    ]),
                ),
            ]),
        )
        .with_ability(Ability::foretell("{5}{R}"))
}
