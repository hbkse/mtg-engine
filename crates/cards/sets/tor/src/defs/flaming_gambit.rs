use crate::ids::FLAMING_GAMBIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Flaming Gambit: Flaming Gambit deals X damage to target player or planeswalker. That player or that planeswalker's controller may choose a creature they control and have Flaming Gambit deal that damage to it instead.
// Flashback {X}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    let player = PlayerRef::TargetOrItsController(0);
    CardDefinition::instant(FLAMING_GAMBIT, "Flaming Gambit", "{X}{R}")
        .spell(
            vec![TargetSpec::player_or_planeswalker()],
            Effect::seq(vec![
                // Rule 608.2d: chosen as it resolves, before any damage.
                Effect::ChooseObjects {
                    chooser: player,
                    filter: ObjectFilter::creature()
                        .controlled_by(ControllerFilter::TargetPlayerOrController(0)),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("instead"),
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::named("instead"),
                        filter: ObjectFilter::creature(),
                    },
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Each(
                            ObjectFilter::creature().among(Objects::named("instead")),
                        ),
                        amount: Amount::X,
                    },
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::X,
                    },
                ),
            ]),
        )
        .with_ability(Ability::flashback("{X}{R}{R}"))
}
