use crate::helpers::*;
use crate::ids::REWEAVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;
use mtg_engine_core::target::SharedQuality;
use mtg_engine_core::target::TargetSpec;

// Reweave: Target permanent's controller sacrifices it. If the player does, they reveal cards from the top of their library until they reveal a permanent card that shares a card type with the sacrificed permanent, put that card onto the battlefield, then shuffle.
// Splice onto Arcane {2}{U}{U} (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(REWEAVE, "Reweave", "{5}{U}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane("{2}{U}{U}"))
        .spell(
            vec![TargetSpec::permanent()],
            Effect::seq(vec![
                Effect::its_controller_sacrifices(Objects::Target(0)).named("sacrificed"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("sacrificed"),
                        n: 1,
                    },
                    Effect::seq(vec![Effect::RevealUntil {
                        player: PlayerRef::ControllerOfTarget(0),
                        filter: permanent_card(FilterZone::Library).shares(
                            SharedQuality::CardType,
                            ObjectFilter::in_zone(FilterZone::Any).with(Predicate::IsTarget(0)),
                        ),
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::ShuffleLibrary,
                        count: None,
                        choose: None,
                    }]),
                ),
            ]),
        )
}
