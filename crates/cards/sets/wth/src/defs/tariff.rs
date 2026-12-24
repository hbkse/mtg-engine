use crate::ids::TARIFF;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, Predicate};

// Tariff: Each player sacrifices the creature they control with the greatest mana value unless they pay that creature's mana cost. If two or more creatures a player controls are tied for greatest, that player chooses one.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TARIFF, "Tariff", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 101.4 (ruling): each player in turn order picks their
            // creature and decides whether to pay; then all the creatures not
            // paid for are sacrificed at the same time.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::seq(vec![
                    // Rule 202.3: the greatest mana value among their
                    // creatures; a tie is theirs to break (608.2d).
                    Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::creature()
                            .controlled_by(ControllerFilter::ThatPlayer)
                            .with(Predicate::GreatestManaValueAmong(Box::new(
                                ObjectFilter::creature(),
                            ))),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }
                    .named("chosen"),
                    // Rule 118.12: "unless they pay that creature's mana
                    // cost": an unpaid one joins those to sacrifice.
                    Effect::PayOrElse {
                        payer: PlayerRef::ThatPlayer,
                        cost: ResolutionCost::ManaCostOf {
                            of: Objects::named("chosen"),
                            reduced_by: 0,
                        },
                        then: None,
                        otherwise: Some(Box::new(Effect::call(
                            "unpaid",
                            Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .among(Objects::named("unpaid")),
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .among(Objects::named("chosen")),
                            ])),
                        ))),
                    },
                ])),
            },
            Effect::sacrifice_by(Objects::named("unpaid"), PlayerRef::EachPlayer),
        ]),
    )
}
