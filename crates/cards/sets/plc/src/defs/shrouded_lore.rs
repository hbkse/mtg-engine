use crate::helpers::*;
use crate::ids::SHROUDED_LORE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shrouded Lore: Target opponent chooses a card in your graveyard. You may pay {B}. If you do, repeat this process except that opponent can't choose a card already chosen for Shrouded Lore. Then put the last chosen card into your hand.
pub fn card() -> CardDefinition {
    // Rule 608.2c: the cards already chosen are tracked through the passes.
    let unchosen = ObjectFilter::card_in_graveyard()
        .you_own()
        .with(Predicate::Not(Box::new(Predicate::Is(Objects::named(
            "chosen so far",
        )))));
    let chosen_so_far = ObjectFilter::card_in_graveyard().any_of(vec![
        ObjectFilter::card_in_graveyard().among(Objects::named("chosen so far")),
        ObjectFilter::card_in_graveyard().among(Objects::named("picked")),
    ]);
    CardDefinition::sorcery(SHROUDED_LORE, "Shrouded Lore", "{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::may_repeat(Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Target(0),
                    filter: unchosen,
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("picked"),
                Effect::call("chosen so far", Objects::Matching(chosen_so_far)),
            ]))
            .paying(ResolutionCost::Mana {
                mana: cost("{B}"),
                life: 0,
            })
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]),
    )
}
