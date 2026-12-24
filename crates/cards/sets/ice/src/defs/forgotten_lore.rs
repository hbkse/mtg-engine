use crate::helpers::*;
use crate::ids::FORGOTTEN_LORE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Forgotten Lore: Target opponent chooses a card in your graveyard. You may pay {G}. If you do, repeat this process except that opponent can't choose a card already chosen for Forgotten Lore. Then put the last chosen card into your hand.
pub fn card() -> CardDefinition {
    // Rule 608.2c: the cards already chosen are tracked through the passes.
    let card = || ObjectFilter::card_in_graveyard();
    let unchosen = card()
        .you_own()
        .with(Predicate::Not(Box::new(Predicate::Is(Objects::named(
            "chosen so far",
        )))));
    let chosen_so_far = card().any_of(vec![
        card().among(Objects::named("chosen so far")),
        card().among(Objects::named("picked")),
    ]);
    CardDefinition::sorcery(FORGOTTEN_LORE, "Forgotten Lore", "{G}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::may_repeat(Effect::seq(vec![
                Effect::choose_objects(PlayerRef::Target(0), unchosen, 1).named("picked"),
                Effect::call("chosen so far", Objects::Matching(chosen_so_far)),
            ]))
            .paying(ResolutionCost::Mana {
                mana: cost("{G}"),
                life: 0,
            })
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]),
    )
}
