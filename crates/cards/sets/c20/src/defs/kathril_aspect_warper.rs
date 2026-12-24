use crate::helpers::*;
use crate::ids::KATHRIL_ASPECT_WARPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::mechanics::hexproof;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Kathril, Aspect Warper: When Kathril enters, put a flying counter on any creature you control if a creature card in your graveyard has flying. Repeat this process for first strike, double strike, deathtouch, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance. Then put a +1/+1 counter on Kathril for each counter put on a creature this way.
pub fn card() -> CardDefinition {
    // "Put a [keyword] counter on any creature you control if a creature
    // card in your graveyard has [keyword]": the creature is chosen as this
    // resolves, for each keyword in turn (608.2c).
    let warp = |counter: &str| {
        Effect::when(
            one_exists(creature_card_in_your_graveyard().with_what_counter_gives(counter)),
            Effect::seq(vec![
                Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                    .named("chosen"),
                put_counters(Objects::named("chosen"), named(counter), 1).joining("put"),
            ]),
        )
    };
    let mut steps: Vec<Effect> = [
        "flying",
        "first strike",
        "double strike",
        "deathtouch",
        "hexproof",
    ]
    .into_iter()
    .map(warp)
    .collect();
    // Rules 122.1b / 702.11d: each variant of hexproof is a kind of counter
    // of its own.
    steps.extend(
        hexproof::QUALITIES
            .iter()
            .map(|quality| warp(&hexproof::counter_name(quality))),
    );
    steps.extend(
        [
            "indestructible",
            "lifelink",
            "menace",
            "reach",
            "trample",
            "vigilance",
        ]
        .into_iter()
        .map(warp),
    );
    steps.push(Effect::PutCounters {
        on: Objects::This,
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::named("put"),
    });
    CardDefinition::creature(
        KATHRIL_ASPECT_WARPER,
        "Kathril, Aspect Warper",
        "{2}{W}{B}{G}",
        &["Nightmare", "Insect"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::seq(steps))
            .with_text("When Kathril enters, put a flying counter on any creature you control if a creature card in your graveyard has flying. Repeat this process for first strike, double strike, deathtouch, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance. Then put a +1/+1 counter on Kathril for each counter put on a creature this way."),
    )
}
