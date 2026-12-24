use crate::helpers::*;
use crate::ids::MOHIAM_IMPERIAL_TRUTHSAYER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mohiam, Imperial Truthsayer: {T}: Look at the top card of target player's library. You may put it into their graveyard.
// At the beginning of your end step, you may pay {2}. When you do, exile the top card of two target players' libraries. For each nonland card exiled this way, its owner loses life equal to its mana value and it becomes plotted. (Its owner may cast it as a sorcery on a later turn without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOHIAM_IMPERIAL_TRUTHSAYER, "Mohiam, Imperial Truthsayer", "{1}{U}{B}", &["Human", "Advisor"], 1, 3)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::player()],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryOf {
                        of: PlayerRef::Target(0),
                        count: 1,
                    },
                    filter: ObjectFilter::card_in_library(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("{T}: Look at the top card of target player's library. You may put it into their graveyard."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}"),
                        life: 0,
                    },
                    // Rule 603.12: a reflexive trigger.
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::player(), TargetSpec::player()],
                        effect: Box::new(Effect::seq(vec![
                            Effect::exile(Objects::TopOfLibrary {
                                of: PlayerRef::EachTargetPlayer,
                                count: Box::new(Amount::Fixed(1)),
                            })
                            .named("exiled"),
                            Effect::ForEachObject {
                                what: Objects::Matching(
                                    ObjectFilter::card_in_exile()
                                        .not_type(CardType::Land)
                                        .among(Objects::named("exiled")),
                                ),
                                effect: Box::new(Effect::seq(vec![
                                    // Rule 108.4a: a card in exile's owner
                                    // stands for its controller.
                                    Effect::LoseLife {
                                        player: PlayerRef::ItsController,
                                        amount: Amount::Quantity {
                                            of: Objects::Affected,
                                            what: Quantity::ManaValue,
                                        },
                                    },
                                    Effect::BecomePlotted(Objects::Affected),
                                ])),
                            },
                        ])),
                    })),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your end step, you may pay {2}. When you do, exile the top card of two target players' libraries. For each nonland card exiled this way, its owner loses life equal to its mana value and it becomes plotted."),
        )
}
