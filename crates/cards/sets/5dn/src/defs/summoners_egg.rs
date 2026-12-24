use crate::ids::SUMMONERS_EGG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Summoner's Egg: Imprint — When this creature enters, you may exile a card from your hand face down.
// When this creature dies, turn the exiled card face up. If it's a creature card, put it onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUMMONERS_EGG, "Summoner's Egg", "{4}", &["Egg"], 0, 4)
.also_type(CardType::Artifact)
.with_ability(Ability::when_enters(Effect::seq(vec![
    Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::HandOf(PlayerRef::Controller), filter: ObjectFilter::card_in_hand(), min: 0, max: 1, destination: CardDestination::Stay, rest: RestDestination::Stay, together: vec![] }.named("taken"),
    // Rules 406.3 / 607.2a: exiled face down, linked to the dies ability.
    Effect::ExileFaceDownWithSource(Objects::named("taken")),
])).with_text("Imprint — When this creature enters, you may exile a card from your hand face down."))
.with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::seq(vec![
                    // Rule 406.3: turned face up in exile, it has its
                    // characteristics again.
                    Effect::TurnFaceUp(Objects::ExiledWithThis).named("turned"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("turned"),
                            filter: ObjectFilter::in_zone(FilterZone::Exile)
                                .with_type(CardType::Creature),
                        },
                        Effect::put_onto_battlefield(Objects::named("turned")),
                    ),
                ]),
            )
            .with_text("When this creature dies, turn the exiled card face up. If it's a creature card, put it onto the battlefield under your control."),
        )
}
