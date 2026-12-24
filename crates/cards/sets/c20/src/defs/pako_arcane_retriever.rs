use crate::helpers::*;
use crate::ids::PAKO_ARCANE_RETRIEVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Pako, Arcane Retriever: Partner with Haldan, Avid Arcanist
// Haste
// Whenever Pako attacks, exile the top card of each player's library and put a fetch counter on each of them. Put a +1/+1 counter on Pako for each noncreature card exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PAKO_ARCANE_RETRIEVER,
        "Pako, Arcane Retriever",
        "{3}{R}{G}",
        &["Elemental", "Dog"],
        3,
        3,
    )
    .legendary()
    .partner_with("Haldan, Avid Arcanist")
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::EachPlayer,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                put_counters(Objects::named("exiled"), named("fetch"), 1),
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: count(
                        ObjectFilter::card_in_exile()
                            .for_any_player()
                            .not_type(CardType::Creature)
                            .among(Objects::named("exiled")),
                    ),
                },
            ]),
        )
        .with_text("Whenever Pako attacks, exile the top card of each player's library and put a fetch counter on each of them. Put a +1/+1 counter on Pako for each noncreature card exiled this way."),
    )
}
